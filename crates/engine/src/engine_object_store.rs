//! Card IDs are stable slot numbers. A branch shares its directory until a
//! write and thereafter shares every untouched block. No store size limit
//! beyond the engine's existing CardId and allocation checks.
use super::{Rows, charge};
use crate::engine::{Object, Player, Zone};
use std::ops::{Deref, DerefMut, Index, IndexMut};
use std::sync::{Arc, OnceLock};

const WIDTH: usize = u32::BITS as usize;

// Only intrinsic row facts belong here. Nothing depends on a player view,
// layer calculation, search world or game revision.
#[derive(Clone, Copy, Default)]
struct Masks {
    projected: u32,
    battlefield: u32,
    command: u32,
    sba: u32,
    deathtouch: u32,
    hands: [u32; 2],
}

impl Masks {
    fn update(&mut self, bit: u32, object: &Object) {
        let set = |mask: &mut u32, yes: bool| {
            *mask = (*mask & !bit) | if yes { bit } else { 0 };
        };
        let permanent = object.zone == Zone::Battlefield;
        set(
            &mut self.projected,
            !matches!(object.zone, Zone::Library | Zone::Outside),
        );
        set(&mut self.battlefield, permanent);
        set(&mut self.command, object.zone == Zone::Command);
        // Copies and tokens can cease outside the battlefield. Leave the
        // precise zone exceptions to the state-based action collector.
        set(
            &mut self.sba,
            permanent || object.is_token() || object.is_spell_copy(),
        );
        set(&mut self.deathtouch, object.deathtouch_since_sba);
        let physical_hand = object.zone == Zone::Hand && object.is_card();
        for (seat, hand) in self.hands.iter_mut().enumerate() {
            set(hand, physical_hand && object.owner.index() == seat);
        }
    }
}

/// The copied payload contains only values. Unused slots are initialized
/// but never queried, compared or exposed, even after a pop and slot reuse.
#[derive(Clone, Copy)]
struct Block {
    objects: [Object; WIDTH],
    len: usize,
    previous: Masks,
    dirty: u32,
}

const _: () = assert!(std::mem::size_of::<Block>() <= 6 * 1024);

#[derive(Clone)]
pub struct Page {
    block: Block,
    // Immutable reads, including simultaneous observations on other threads,
    // may fill this cell. It is never part of snapshot equality or Debug.
    current: OnceLock<Masks>,
}

fn bits(mut mask: u32) -> impl Iterator<Item = usize> {
    std::iter::from_fn(move || {
        if mask == 0 {
            return None;
        }
        let slot = mask.trailing_zeros() as usize;
        mask &= mask - 1;
        Some(slot)
    })
}

impl Page {
    fn new(first: Object) -> Self {
        Self {
            block: Block {
                objects: [first; WIDTH],
                len: 1,
                previous: Masks::default(),
                dirty: 1,
            },
            current: OnceLock::new(),
        }
    }

    fn live_rows(&self) -> &[Object] {
        &self.block.objects[..self.block.len]
    }

    fn masks(&self) -> &Masks {
        self.current.get_or_init(|| {
            let mut masks = self.block.previous;
            for i in bits(self.block.dirty) {
                #[cfg(feature = "test-support")]
                REFRESHED.set(REFRESHED.get() + 1);
                masks.update(1 << i, &self.block.objects[i]);
            }
            masks
        })
    }

    // Invalidate before lending a mutable reference, even if the writer
    // unwinds. A subsequent edit must keep all previously dirtied slots.
    fn edit(&mut self, dirty: u32) -> &mut Block {
        if let Some(index) = self.current.take() {
            self.block.previous = index;
            self.block.dirty = 0;
        }
        self.block.dirty |= dirty;
        &mut self.block
    }
}

#[cfg(feature = "test-support")]
thread_local! {
    static REFRESHED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone)]
pub(in crate::engine) struct ObjectStore(Arc<Table>);

/// Borrowing the whole table reserves a full pass. The page directory
/// below is accessed under that reservation, without a second page charge.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(in crate::engine) struct Table {
    pages: Rows<Arc<Page>>,
    len: usize,
}

impl Clone for Table {
    fn clone(&self) -> Self {
        Self {
            pages: self.pages.0.clone().into(),
            len: self.len,
        }
    }
}

impl From<Vec<Object>> for ObjectStore {
    fn from(rows: Vec<Object>) -> Self {
        let pages = rows
            .chunks(WIDTH)
            .map(|chunk| {
                let mut page = Page::new(chunk[0]);
                page.block.objects[..chunk.len()].copy_from_slice(chunk);
                page.block.len = chunk.len();
                page.block.dirty = u32::MAX >> (WIDTH - chunk.len());
                Arc::new(page)
            })
            .collect();
        Self(Arc::new(Table {
            pages,
            len: rows.len(),
        }))
    }
}

impl PartialEq for ObjectStore {
    fn eq(&self, other: &Self) -> bool {
        charge(self.0.len);
        self.ptr_eq(other)
            || (self.0.len == other.0.len
                && self
                    .0
                    .pages
                    .0
                    .iter()
                    .zip(&other.0.pages.0)
                    .all(|(a, b)| Arc::ptr_eq(a, b) || a.live_rows() == b.live_rows()))
    }
}

impl Eq for ObjectStore {}

impl std::fmt::Debug for ObjectStore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(self.0.iter()).finish()
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ObjectStore {
    #[inline]
    pub(in crate::engine) fn len(&self) -> usize {
        charge(1);
        self.0.len
    }

    // Count initialized blocks, including their masks and the unused
    // tail of the last fixed array. Exclude allocator and Arc headers.
    pub(in crate::engine) fn owned_bytes(&self) -> usize {
        std::mem::size_of::<Table>()
            + self.len().div_ceil(WIDTH)
                * (std::mem::size_of::<Arc<Page>>() + std::mem::size_of::<Page>())
    }

    #[inline]
    pub(in crate::engine) fn get(&self, index: usize) -> Option<&Object> {
        charge(1);
        self.0.get(index)
    }

    pub(in crate::engine) fn ptr_eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

#[cfg(feature = "test-support")]
impl crate::engine::Game {
    /// Dirty slots consumed by derived zone indexes on this thread.
    pub fn take_indexed_object_work() -> usize {
        REFRESHED.replace(0)
    }
}

impl Index<usize> for ObjectStore {
    type Output = Object;
    #[inline]
    fn index(&self, index: usize) -> &Self::Output {
        let row = &self.0[index];
        charge(1);
        row
    }
}

impl IndexMut<usize> for ObjectStore {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        &mut self.deref_mut()[index]
    }
}

impl Deref for ObjectStore {
    type Target = Table;
    #[inline]
    fn deref(&self) -> &Self::Target {
        charge(self.0.len);
        &self.0
    }
}

impl DerefMut for ObjectStore {
    fn deref_mut(&mut self) -> &mut Self::Target {
        // Same allowance whether or not this branch shares its data.
        charge(self.0.len);
        Arc::make_mut(&mut self.0)
    }
}

impl Index<usize> for Table {
    type Output = Object;
    #[inline]
    fn index(&self, index: usize) -> &Self::Output {
        assert!(index < self.len);
        &self.pages.0[index / WIDTH].block.objects[index % WIDTH]
    }
}

impl IndexMut<usize> for Table {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        assert!(index < self.len);
        let slot = index % WIDTH;
        &mut Arc::make_mut(&mut self.pages.0[index / WIDTH])
            .edit(1 << slot)
            .objects[slot]
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Table {
    #[inline]
    pub(in crate::engine) fn get(&self, index: usize) -> Option<&Object> {
        (index < self.len).then(|| &self[index])
    }

    pub(in crate::engine) fn get_mut(&mut self, index: usize) -> Option<&mut Object> {
        (index < self.len).then(|| &mut self[index])
    }

    pub(in crate::engine) fn iter(&self) -> impl DoubleEndedIterator<Item = &Object> {
        self.pages.0.iter().flat_map(|page| page.live_rows())
    }

    pub(in crate::engine) fn iter_mut(&mut self) -> impl Iterator<Item = &mut Object> {
        <[_]>::iter_mut(&mut self.pages.0).flat_map(|page| {
            let len = page.block.len;
            let block = Arc::make_mut(page).edit(u32::MAX >> (WIDTH - len));
            &mut block.objects[..len]
        })
    }

    // Keep the former contiguous table's overflow check. Reserve the
    // directory in one transaction. Like other Arc::make_mut operations,
    // individual block allocations use the global allocator.
    pub(in crate::engine) fn try_reserve(&mut self, additional: usize) -> Option<()> {
        let total = self.len.checked_add(additional)?;
        std::alloc::Layout::array::<Object>(total).ok()?;
        let extra = total.div_ceil(WIDTH) - self.pages.0.len();
        Vec::try_reserve(&mut self.pages.0, extra).ok()
    }

    pub(in crate::engine) fn push(&mut self, object: Object) {
        let slot = self.len % WIDTH;
        if slot == 0 {
            self.pages.0.push(Arc::new(Page::new(object)));
        } else {
            let block = Arc::make_mut(&mut self.pages.0[self.len / WIDTH]).edit(1 << slot);
            block.objects[slot] = object;
            block.len += 1;
        }
        self.len += 1;
    }

    pub(in crate::engine) fn pop(&mut self) -> Option<Object> {
        let index = self.len.checked_sub(1)?;
        let last = self[index];
        self.len = index;
        let slot = index % WIDTH;
        if slot == 0 {
            Vec::pop(&mut self.pages.0);
        } else {
            let page = Arc::make_mut(&mut self.pages.0[index / WIDTH]);
            // Dropping a row invalidates its membership in every mask.
            page.current.take();
            page.block.len = slot;
            page.block.previous = Masks::default();
            page.block.dirty = (1 << slot) - 1;
        }
        Some(last)
    }

    #[cfg(feature = "test-support")]
    pub fn clear(&mut self) {
        Vec::clear(&mut self.pages.0);
        self.len = 0;
    }
}

// A funding request can additionally involve a specific hidden object,
// e.g. the library card being cast. Merge those IDs into the scan by block.
pub(in crate::engine) struct ExtraRows(Vec<u32>);

impl ExtraRows {
    pub(in crate::engine) fn new(len: usize) -> Self {
        // Reserve one step per logical row, including table initialization.
        let words = len.div_ceil(WIDTH);
        charge(len - words);
        Self(super::table(0, words))
    }

    pub(in crate::engine) fn insert(&mut self, id: usize) {
        self.0[id / WIDTH] |= 1 << (id % WIDTH);
    }

    pub(in crate::engine) fn contains(&self, id: usize) -> bool {
        self.0[id / WIDTH] & (1 << (id % WIDTH)) != 0
    }
}

impl Table {
    fn matching(&self, select: impl Fn(&Masks) -> u32) -> impl Iterator<Item = (usize, &Object)> {
        self.pages
            .0
            .iter()
            .enumerate()
            .flat_map(move |(block, page)| {
                bits(select(page.masks()))
                    .map(move |slot| (block * WIDTH + slot, &page.block.objects[slot]))
            })
    }

    pub(in crate::engine) fn projected(&self) -> impl Iterator<Item = (usize, &Object)> {
        self.matching(|m| m.projected)
    }

    pub(in crate::engine) fn funding_rows<'a>(
        &'a self,
        extra: &'a ExtraRows,
        include_library: bool,
    ) -> impl Iterator<Item = (usize, &'a Object)> {
        self.pages
            .0
            .iter()
            .enumerate()
            .flat_map(move |(block, page)| {
                let mask = if include_library {
                    u32::MAX >> (WIDTH - page.block.len)
                } else {
                    page.masks().projected | extra.0[block]
                };
                bits(mask).map(move |slot| (block * WIDTH + slot, &page.live_rows()[slot]))
            })
    }

    pub(in crate::engine) fn battlefield(&self) -> impl Iterator<Item = (usize, &Object)> {
        self.matching(|m| m.battlefield)
    }

    pub(in crate::engine) fn providers(&self) -> impl Iterator<Item = (usize, &Object)> {
        self.matching(|m| m.battlefield | m.command)
    }

    pub(in crate::engine) fn sba_candidates(&self) -> impl Iterator<Item = (usize, &Object)> {
        self.matching(|m| m.sba)
    }

    pub(in crate::engine) fn has_deathtouch_history(&self) -> bool {
        self.pages.0.iter().any(|page| page.masks().deathtouch != 0)
    }

    pub(in crate::engine) fn hand_count(&self, player: Player) -> usize {
        self.pages
            .0
            .iter()
            .map(|page| page.masks().hands[player.index()].count_ones() as usize)
            .sum()
    }

    // These callers charged both a full table borrow and a legality_work::rows scan.
    pub(in crate::engine) fn rows(&self) -> impl DoubleEndedIterator<Item = &Object> {
        charge(self.len);
        self.iter()
    }
}
