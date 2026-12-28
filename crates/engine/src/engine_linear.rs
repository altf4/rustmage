//! Fixed-width ordering and membership, and single-pass evaluation of
//! immutable card predicates.

/// Walk the printed program, including nested modes, in source order.
/// A mode's targets follow its program to preserve the order of the
/// public counter facts captured for a spell.
pub(super) enum Printed<'a> {
    Instruction(&'a super::Instruction),
    Targets(super::TargetPlan),
}

pub(super) fn printed(mut program: &[super::Instruction]) -> impl Iterator<Item = Printed<'_>> {
    use super::Instruction;
    enum Rest<'a> {
        Program(&'a [Instruction]),
        Mode(&'a super::SpellMode),
        Targets(super::TargetPlan),
    }
    let mut rest = Vec::new();
    std::iter::from_fn(move || {
        loop {
            if let Some((first, tail)) = program.split_first() {
                program = tail;
                match first {
                    Instruction::Modal(modes)
                    | Instruction::ModalRandom(modes)
                    | Instruction::ModalOnce(modes)
                    | Instruction::ModalOncePerTurn(modes)
                    | Instruction::ModalUpToX { modes, .. }
                    | Instruction::ModalUpToStat { modes, .. } => {
                        rest.push(Rest::Program(tail));
                        rest.extend(modes.iter().rev().map(Rest::Mode));
                        program = &[];
                    }
                    _ => return Some(Printed::Instruction(first)),
                }
            } else {
                match rest.pop()? {
                    Rest::Program(tail) => program = tail,
                    Rest::Mode(mode) => {
                        rest.push(Rest::Targets(mode.targets));
                        program = mode.program;
                    }
                    Rest::Targets(targets) => return Some(Printed::Targets(targets)),
                }
            }
        }
    })
}

pub(super) fn instructions(
    program: &[super::Instruction],
) -> impl Iterator<Item = &super::Instruction> {
    printed(program).filter_map(|part| match part {
        Printed::Instruction(step) => Some(step),
        Printed::Targets(_) => None,
    })
}

/// Test the sampled quantities of a program, including its nested modes.
pub(super) fn reads_amount(
    program: &[super::Instruction],
    predicate: impl Fn(super::AmountValue) -> bool + Copy,
) -> bool {
    instructions(program).any(|instruction| instruction.reads_amount(predicate))
}

// A printed formula is a tree of refinements and sums. Traverse its
// actual operands from left to right, keeping just the outstanding
// operations. A literal (the usual case) needs no allocation.
enum Formula<T: 'static> {
    Literal,
    Unary(T),
    Sum(&'static [T]),
}
fn number<T: Copy + 'static, N: Copy + Default>(
    mut term: T,
    children: impl Fn(T) -> Formula<T>,
    literal: impl Fn(T) -> N,
    unary: impl Fn(T, N) -> N,
    add: impl Fn(N, N) -> N,
) -> N {
    enum Frame<T: 'static, N> {
        Unary(T),
        Sum(N, &'static [T]),
    }
    let mut pending = Vec::new();
    loop {
        let mut result = match children(term) {
            Formula::Literal => literal(term),
            Formula::Unary(child) => {
                pending.push(Frame::Unary(term));
                term = child;
                continue;
            }
            Formula::Sum([]) => N::default(),
            Formula::Sum([first, rest @ ..]) => {
                pending.push(Frame::Sum(N::default(), rest));
                term = *first;
                continue;
            }
        };
        loop {
            match pending.pop() {
                None => return result,
                Some(Frame::Unary(op)) => result = unary(op, result),
                Some(Frame::Sum(total, rest)) => {
                    result = add(total, result);
                    if let Some((next, tail)) = rest.split_first() {
                        pending.push(Frame::Sum(result, tail));
                        term = *next;
                        break;
                    }
                }
            }
        }
    }
}

pub(super) fn amount(value: super::AmountValue, read: impl Fn(super::AmountValue) -> u128) -> u128 {
    use super::{AmountValue::*, CapacityExt};
    number(
        value,
        |v| match v {
            Divided { value, .. } | Reduced { value, .. } | Multiple { value, .. } => {
                Formula::Unary(*value)
            }
            Sum(terms) => Formula::Sum(terms),
            _ => Formula::Literal,
        },
        read,
        |op, n| match op {
            Divided { divisor, .. } => n / u128::from(divisor.get()),
            Reduced { by, .. } => n.saturating_sub(u128::from(by)),
            Multiple { factor, .. } => n
                .checked_mul(u128::from(factor))
                .capacity("effect amount representation exhausted"),
            _ => unreachable!(),
        },
        |a, b| a.checked_add(b).capacity("effect sum exhausted"),
    )
}

pub(super) fn stat(value: super::StatValue, read: impl Fn(super::StatValue) -> i128) -> i128 {
    use super::{CapacityExt, StatValue::*};
    number(
        value,
        |v| match v {
            Parity { value, .. } | Not(value) | AtLeast { value, .. } | GroupsOf { value, .. } => {
                Formula::Unary(*value)
            }
            Sum(terms) => Formula::Sum(terms),
            _ => Formula::Literal,
        },
        read,
        |op, n| match op {
            Parity { odd, .. } => i128::from((n % 2 != 0) == odd),
            Not(_) => i128::from(n == 0),
            AtLeast { minimum, .. } => i128::from(n >= i128::from(minimum)),
            GroupsOf { size, .. } => n.max(0) / i128::from(size.get()),
            _ => unreachable!(),
        },
        |a, b| a.checked_add(b).capacity("stat sum exhausted"),
    )
}

pub(super) use crate::cards::predicates::{Term, evaluate};

/// Maximum matching to a fixed set of type or subtype slots. Each input
/// names its eligible slots with one machine word. Keep the mask of each
/// occupant so displacing it never requires revisiting the input list.
/// A slot is discovered at most once per input. No stack or backtracking.
pub(super) fn filled_slots(masks: impl Iterator<Item = u64>, slots: usize) -> usize {
    debug_assert!(slots <= u64::BITS as usize);
    let mut owners = [0u64; 64];
    let mut count = 0;
    for mask in masks {
        if count == slots {
            break;
        }
        let mut pending = mask;
        let mut seen = mask;
        let mut predecessor = [None; 64];
        while pending != 0 {
            let mut slot = pending.trailing_zeros() as usize;
            pending &= pending - 1;
            if owners[slot] == 0 {
                while let Some(previous) = predecessor[slot] {
                    owners[slot] = owners[previous];
                    slot = previous;
                }
                owners[slot] = mask;
                count += 1;
                break;
            }
            let mut next = owners[slot] & !seen;
            seen |= next;
            pending |= next;
            while next != 0 {
                predecessor[next.trailing_zeros() as usize] = Some(slot);
                next &= next - 1;
            }
        }
    }
    count
}

// Stable ordering for rules IDs. Each pass uses a constant number of buckets.
pub(super) fn order<T>(values: &mut Vec<T>, key: impl Fn(&T) -> u128) {
    super::legality_work::charge(values.len());
    if values.is_sorted_by_key(&key) {
        return;
    }
    let anchor = key(&values[0]);
    let mut differs = values.iter().fold(0, |mask, v| mask | (key(v) ^ anchor));
    let mut bins: [Vec<T>; 16] = Default::default();
    let mut shift = 0;
    while differs != 0 {
        if differs & 15 != 0 {
            for v in values.drain(..) {
                bins[((key(&v) >> shift) & 15) as usize].push(v);
            }
            for bin in &mut bins {
                values.append(bin);
            }
        }
        shift += 4;
        differs >>= 4;
    }
}

/// Remove duplicate granted prices without changing which provider wins
/// a tie. Seven u32 amounts take two stable radix keys, including high
/// bits. No dependence on the magnitude of a price.
pub(super) fn distinct_costs(costs: Vec<super::ManaCost>) -> Vec<super::ManaCost> {
    if costs.len() < 2 {
        return costs;
    }
    let mut indexed: Vec<_> = costs.into_iter().enumerate().collect();
    let pack = |v: u128, x: u32| (v << 32) | u128::from(x);
    order(&mut indexed, |(_, p)| {
        p.colored[..4].iter().copied().fold(0, pack)
    });
    order(&mut indexed, |(_, p)| {
        p.colored[4..]
            .iter()
            .copied()
            .fold(u128::from(p.generic), pack)
    });
    indexed.dedup_by_key(|(_, p)| *p);
    order(&mut indexed, |(i, _)| *i as u128);
    indexed.into_iter().map(|(_, price)| price).collect()
}

/// A price may depend on an exact amount or on the interval between
/// two discontinuities. Bound the *number of world-wide probes*, not
/// the amount, and never merge across an omitted boundary. Keep both ends
/// of exceptionally fragmented domains. A normal numeric range occupies
/// one band regardless of the magnitude of its upper bound.
pub(super) fn price_bands<I>(values: I) -> impl Iterator<Item = I::Item>
where
    I: ExactSizeIterator,
{
    const EDGE: usize = 32;
    let skip = values.len().saturating_sub(EDGE * 2);
    values
        .enumerate()
        .filter_map(move |(i, value)| (i < EDGE || i >= EDGE + skip).then_some(value))
}

pub(super) fn card_ids(ids: &[super::CardId]) -> IdSet {
    let mut selected = IdSet::default();
    for &id in ids {
        selected.insert(id);
    }
    selected
}

pub(super) fn identity(r: Option<super::ObjectRef>) -> u128 {
    r.map_or(0, |r| {
        1 + ((u128::from(r.card) << 64) | u128::from(r.generation))
    })
}
#[cfg(feature = "test-support")]
thread_local! {
    static MEMBERSHIP_WORK: std::cell::Cell<(usize,usize)> = const { std::cell::Cell::new((0,0)) };
}
#[cfg(feature = "test-support")]
impl super::Game {
    /// Inserts and probes, irrespective of the order or numeric values of the keys.
    pub fn take_membership_work() -> (usize, usize) {
        MEMBERSHIP_WORK.replace((0, 0))
    }
}

/// Numeric membership without comparison trees or hash-collision chains.
/// Each path in this compressed binary trie tests strictly descending bits.
/// At most 128 probes and two new nodes per distinct key.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct IdIndex {
    nodes: Vec<Node>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Node {
    Leaf(u128, usize),
    Branch { bit: u32, children: [usize; 2] },
}

#[derive(Default)]
pub(super) struct IdSet(IdIndex);

impl IdSet {
    pub(super) fn cards(cards: &[super::CardId]) -> Self {
        let mut ids = Self::default();
        for &id in cards {
            ids.insert(id);
        }
        ids
    }
    pub(super) fn objects(objects: &[super::ObjectRef]) -> Self {
        let mut ids = Self::default();
        for &r in objects {
            ids.insert(identity(Some(r)));
        }
        ids
    }
    pub(super) fn len(&self) -> usize {
        self.0.nodes.len().div_ceil(2)
    }
    pub(super) fn contains(&self, key: impl Into<u128>) -> bool {
        self.0.get(key.into()).is_some()
    }
    pub(super) fn insert(&mut self, key: impl Into<u128>) -> bool {
        self.0.insert(key.into(), 0).is_none()
    }
}
impl IdIndex {
    fn leaf(&self, key: u128) -> (u128, usize) {
        let mut i = 0;
        loop {
            match self.nodes[i] {
                Node::Leaf(value, row) => return (value, row),
                Node::Branch { bit, children } => i = children[((key >> bit) & 1) as usize],
            }
        }
    }
    pub(super) fn get(&self, key: u128) -> Option<usize> {
        super::legality_work::charge(1);
        #[cfg(feature = "test-support")]
        MEMBERSHIP_WORK.set((MEMBERSHIP_WORK.get().0, MEMBERSHIP_WORK.get().1 + 1));
        if self.nodes.is_empty() {
            return None;
        }
        let (found, index) = self.leaf(key);
        (found == key).then_some(index)
    }
    /// Keep the first row, returning its position if the key already exists.
    pub(super) fn insert(&mut self, key: u128, index: usize) -> Option<usize> {
        super::legality_work::charge(1);
        #[cfg(feature = "test-support")]
        MEMBERSHIP_WORK.set((MEMBERSHIP_WORK.get().0 + 1, MEMBERSHIP_WORK.get().1));
        if self.nodes.is_empty() {
            self.nodes.push(Node::Leaf(key, index));
            return None;
        }
        let (found, previous) = self.leaf(key);
        let diff = found ^ key;
        if diff == 0 {
            return Some(previous);
        }
        let split = 127 - diff.leading_zeros();
        let mut i = 0;
        while let Node::Branch { bit, children } = self.nodes[i]
            && bit > split
        {
            i = children[((key >> bit) & 1) as usize];
        }
        let old = self.nodes.len();
        self.nodes.push(self.nodes[i]);
        self.nodes.push(Node::Leaf(key, index));
        let side = ((key >> split) & 1) as usize;
        self.nodes[i] = Node::Branch {
            bit: split,
            children: [old + 1 - side, old + side],
        };
        None
    }
}

/// Sparse row groups use the same fixed-width, non-hashing index.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct IdMap<T> {
    positions: IdIndex,
    values: Vec<T>,
}
impl<T: Default> IdMap<T> {
    pub(super) fn owned_bytes(&self) -> usize {
        self.positions.nodes.len() * std::mem::size_of::<Node>()
            + self.values.len() * std::mem::size_of::<T>()
    }

    pub(super) fn values(&self) -> &[T] {
        &self.values
    }

    pub(super) fn get(&self, key: u128) -> Option<&T> {
        self.positions.get(key).map(|i| &self.values[i])
    }
    pub(super) fn entry(&mut self, key: u128) -> &mut T {
        let next = self.values.len();
        let i = self.positions.insert(key, next).unwrap_or_else(|| {
            self.values.push(T::default());
            next
        });
        &mut self.values[i]
    }
}

/// The catalogue and its face names are fixed independently of the board.
/// Split and canonicalize as in card_names::same_name.
pub(super) fn name_keys(name: &'static str) -> impl Iterator<Item = &'static str> {
    name.split(" // ")
        .filter(|n| !n.is_empty())
        .map(crate::card_names::comparison_key)
}

pub(super) fn target(value: super::Target) -> u128 {
    use super::Target;
    match value {
        Target::Player(p) => p.index() as u128,
        Target::Card(id) => (1 << 64) | u128::from(id),
        Target::Spell(id) => (2 << 64) | u128::from(id),
        Target::Stack(serial) => (3 << 64) | u128::from(serial),
    }
}
pub(super) fn bound(value: &super::BoundTarget) -> u128 {
    (u128::from(value.group) << 66) | target(value.target)
}
