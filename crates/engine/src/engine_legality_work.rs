//! A shared work allowance across nested, read-only rules queries.
//!
//! Charge inputs before scanning shared tables or building dependency
//! products. A raw check never gets credit for rejected candidates or
//! hypothetical actions. This backstop complements the design limits on
//! each algorithm. No gameplay decision depends on time or machine speed.
use super::*;
use std::cell::Cell;

#[path = "engine_object_store.rs"]
pub(super) mod object_store;

// The constant pays for the fixed alphabets and the combat tables. Extra
// work scales with input records, never a balance, X or a counter value.
const FIXED: usize = 262_144;
const PER_RECORD: usize = 8_192;

// Payment windows can have multiple colors per grant. Allow a fixed
// amount for the bounded source table, once per root regardless of
// how many modes or nested payment checks it encounters.
const PAYMENT_TABLE: usize = 2_097_152;

thread_local! {
    static LEFT: Cell<Option<usize>> = const { Cell::new(None) };
}

/// Cross-decision memoization must never affect a deterministic work allowance.
pub(super) fn metered() -> bool {
    LEFT.get().is_some()
}

/// Plain vectors in state can be reached through many layers of borrowed
/// queries. Debit a scan when the vector escapes as a slice, including
/// `iter`, `contains`, a borrowed `for` loop, or a helper taking `&[T]`.
/// Keep the same storage and clone semantics as Vec. Point lookups must
/// stay cheap even when the caller visits every index.
#[repr(transparent)]
#[derive(Debug, Eq)]
pub struct Rows<T>(Vec<T>);
impl<T: std::hash::Hash> std::hash::Hash for Rows<T> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        charge(self.len());
        self.0.hash(state);
    }
}

impl<T: PartialEq> PartialEq for Rows<T> {
    fn eq(&self, other: &Self) -> bool {
        charge(self.len());
        self.0 == other.0
    }
}

// The test fixtures compare declarations directly with their expected
// arrays or vectors, including order and duplicate entries.
#[cfg(feature = "test-support")]
impl<T: PartialEq, const N: usize> PartialEq<[T; N]> for Rows<T> {
    fn eq(&self, other: &[T; N]) -> bool {
        self.as_slice() == other
    }
}

#[cfg(feature = "test-support")]
impl<T: PartialEq> PartialEq<Vec<T>> for Rows<T> {
    fn eq(&self, other: &Vec<T>) -> bool {
        self.as_slice() == other.as_slice()
    }
}

impl<T> Rows<T> {
    /// Return only empty capacity to temporary storage. Destructors must
    /// never debit a work meter (they can run during a capacity unwind).
    pub(super) fn take_empty_buffer(&mut self) -> Vec<T> {
        self.0.clear();
        std::mem::take(&mut self.0)
    }

    pub fn push(&mut self, row: T) {
        Vec::push(&mut self.0, row)
    }
    pub fn len(&self) -> usize {
        Vec::len(&self.0)
    }
    pub fn is_empty(&self) -> bool {
        Vec::is_empty(&self.0)
    }
    pub fn first(&self) -> Option<&T> {
        charge(1);
        <[T]>::first(&self.0)
    }
    pub fn last(&self) -> Option<&T> {
        charge(1);
        <[T]>::last(&self.0)
    }
    // Updating the newest packet is a point access, just like reading it.
    pub fn last_mut(&mut self) -> Option<&mut T> {
        charge(1);
        <[T]>::last_mut(&mut self.0)
    }
    pub fn get(&self, index: usize) -> Option<&T> {
        charge(1);
        <[T]>::get(&self.0, index)
    }
    pub(super) fn search_ordered_key<K: Ord>(
        &self,
        key: &K,
        mut read: impl FnMut(&T) -> K,
    ) -> Result<usize, usize> {
        self.0.binary_search_by_key(key, |row| {
            charge(1);
            read(row)
        })
    }
    /// Popping the last row reads no other element in the owned list.
    pub(super) fn pop_last(&mut self) -> Option<T> {
        charge(1);
        self.0.pop()
    }
    pub fn get_mut(&mut self, index: usize) -> Option<&mut T> {
        charge(1);
        <[T]>::get_mut(&mut self.0, index)
    }
}

impl<T> Default for Rows<T> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl<T: Copy> Rows<T> {
    // Appending to owned storage never scans its existing prefix. Pay
    // for the input once, including when several grants share a recipient.
    pub(super) fn append_rows(&mut self, added: &[T]) {
        charge(added.len());
        self.0.extend_from_slice(added);
    }
}

impl<T: Clone> Clone for Rows<T> {
    fn clone(&self) -> Self {
        charge(self.len());
        Self(self.0.to_vec())
    }
}

impl<T: Clone> From<&[T]> for Rows<T> {
    fn from(source: &[T]) -> Self {
        Self(rows(source).to_vec())
    }
}

impl<T> From<Vec<T>> for Rows<T> {
    fn from(rows: Vec<T>) -> Self {
        Self(rows)
    }
}

impl<T> From<Rows<T>> for Vec<T> {
    fn from(rows: Rows<T>) -> Self {
        charge(rows.len());
        rows.0
    }
}
impl<T> FromIterator<T> for Rows<T> {
    fn from_iter<I: IntoIterator<Item = T>>(items: I) -> Self {
        Self(Vec::from_iter(items))
    }
}

impl<T> std::ops::Deref for Rows<T> {
    type Target = Vec<T>;
    #[inline]
    fn deref(&self) -> &Self::Target {
        charge(self.len());
        &self.0
    }
}

impl<T> std::ops::DerefMut for Rows<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        charge(self.len());
        &mut self.0
    }
}

// Index includes range syntax. A range can escape to another helper as
// an ordinary slice. Reserve the length borrowed, including for rows[..].
pub(crate) trait IndexWork {
    fn rows_read(&self) -> usize;
}
impl<T> IndexWork for T {
    fn rows_read(&self) -> usize {
        1
    }
}
impl<T> IndexWork for [T] {
    fn rows_read(&self) -> usize {
        self.len()
    }
}

impl<T, I: std::slice::SliceIndex<[T]>> std::ops::Index<I> for Rows<T>
where
    I::Output: IndexWork,
{
    type Output = I::Output;
    fn index(&self, i: I) -> &Self::Output {
        let rows = &self.0[i];
        charge(IndexWork::rows_read(rows));
        rows
    }
}
impl<T, I: std::slice::SliceIndex<[T]>> std::ops::IndexMut<I> for Rows<T>
where
    I::Output: IndexWork,
{
    fn index_mut(&mut self, i: I) -> &mut Self::Output {
        let rows = &mut self.0[i];
        charge(IndexWork::rows_read(rows));
        rows
    }
}

impl<'a, T> IntoIterator for &'a Rows<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
impl<'a, T> IntoIterator for &'a mut Rows<T> {
    type Item = &'a mut T;
    type IntoIter = std::slice::IterMut<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        charge(self.len());
        self.0.iter_mut()
    }
}
impl<T> IntoIterator for Rows<T> {
    type Item = T;
    type IntoIter = std::vec::IntoIter<T>;
    fn into_iter(self) -> Self::IntoIter {
        charge(self.len());
        self.0.into_iter()
    }
}

// Some callback chains have only bool as their return channel. "No" would
// become "yes" under negation. Leave the whole check before answering it,
// just like a manual handoff during auto-tap. Catch no other signal.
struct Manual;

#[cfg(feature = "test-support")]
thread_local! {
    static TEST_LIMIT: Cell<Option<usize>> = const { Cell::new(None) };
}

// Count rows exposed to membership probes independently of the shared
// allowance. In particular, an uncharged scan must fail its regression
// even on boards too small to exhaust the normal work budget.
#[cfg(feature = "test-support")]
thread_local! {
    static RELATION_READS: Cell<usize> = const { Cell::new(0) };
    // Public object views read turn history independently of face-down,
    // copy, and pending replacement relations.
    static ENTRY_HISTORY_ROWS: Cell<usize> = const { Cell::new(0) };
    static LAND_NONMANA_ROWS: Cell<usize> = const { Cell::new(0) };
    static ENCHANTED_PLAYER_LAYER_ROWS: Cell<usize> = const { Cell::new(0) };
    static LAYER_SIX_DEPENDENCY_ROWS: Cell<usize> = const { Cell::new(0) };
    static ENCHANTED_PLAYER_ENTRY_PREVIEWS: Cell<usize> = const { Cell::new(0) };
    static FLYING_ATTACK_PROVIDER_ROWS: Cell<usize> = const { Cell::new(0) };
    static SOURCE_CONDITIONAL_KEYWORD_ROWS: Cell<usize> = const { Cell::new(0) };
    static DAMAGE_REDIRECTION_SUFFIX_ROWS: Cell<usize> = const { Cell::new(0) };
    static DAMAGE_BATCH_KEY_COMPARISONS: Cell<usize> = const { Cell::new(0) };
    static DAMAGE_PROHIBITION_PROVIDER_ROWS: Cell<usize> = const { Cell::new(0) };
    // Separate menu construction, display and a single raw proposal.
    static CHOICE_CHECKS: Cell<usize> = const { Cell::new(0) };
    static CONTROL_ATTACHMENT_VISITS: Cell<usize> = const { Cell::new(0) };
    static CONTROL_BATCH_ROWS: Cell<usize> = const { Cell::new(0) };
    static DEPARTURE_OBSERVER_ROWS: Cell<usize> = const { Cell::new(0) };
    static LIBRARY_BOTTOM_SLOT_MOVES: Cell<usize> = const { Cell::new(0) };
    static STACK_SPELL_BATCH_ROWS: Cell<usize> = const { Cell::new(0) };
    static SOURCE_DEPARTURE_WITNESS_ROWS: Cell<usize> = const { Cell::new(0) };
    static CAST_TIMING_PROVIDER_ROWS: Cell<usize> = const { Cell::new(0) };
    static STATIC_SPELL_TAX_ROWS: Cell<usize> = const { Cell::new(0) };
}
#[inline]
pub(super) fn departure_observer_rows(_rows: usize) {
    #[cfg(feature = "test-support")]
    DEPARTURE_OBSERVER_ROWS.set(DEPARTURE_OBSERVER_ROWS.get().saturating_add(_rows));
}

#[inline]
pub(super) fn relation_reads(_rows: usize) {
    #[cfg(feature = "test-support")]
    RELATION_READS.set(RELATION_READS.get().saturating_add(_rows));
}
#[inline]
pub(super) fn entry_history_rows(_rows: usize) {
    #[cfg(feature = "test-support")]
    ENTRY_HISTORY_ROWS.set(ENTRY_HISTORY_ROWS.get().saturating_add(_rows));
}
#[cfg(feature = "test-support")]
pub(super) fn choice_check() {
    CHOICE_CHECKS.set(CHOICE_CHECKS.get() + 1);
}
#[cfg(feature = "test-support")]
pub(super) fn control_attachment_visits(rows: usize) {
    CONTROL_ATTACHMENT_VISITS.set(CONTROL_ATTACHMENT_VISITS.get().saturating_add(rows));
}

#[cfg(feature = "test-support")]
pub(super) fn control_batch_rows(rows: usize) {
    CONTROL_BATCH_ROWS.set(CONTROL_BATCH_ROWS.get().saturating_add(rows));
}

#[cfg(feature = "test-support")]
pub(super) fn library_bottom_slot_moves(slots: usize) {
    LIBRARY_BOTTOM_SLOT_MOVES.set(LIBRARY_BOTTOM_SLOT_MOVES.get().saturating_add(slots));
}

#[inline]
pub(super) fn cast_timing_provider_row() {
    #[cfg(feature = "test-support")]
    CAST_TIMING_PROVIDER_ROWS.set(CAST_TIMING_PROVIDER_ROWS.get().saturating_add(1));
}

#[inline]
pub(super) fn stack_spell_batch_rows(_rows: usize) {
    #[cfg(feature = "test-support")]
    STACK_SPELL_BATCH_ROWS.set(STACK_SPELL_BATCH_ROWS.get().saturating_add(_rows));
}

#[inline]
pub(super) fn source_departure_witness_rows(_rows: usize) {
    #[cfg(feature = "test-support")]
    SOURCE_DEPARTURE_WITNESS_ROWS.set(SOURCE_DEPARTURE_WITNESS_ROWS.get().saturating_add(_rows));
}

#[inline]
pub(super) fn static_spell_tax_rows(_rows: usize) {
    #[cfg(feature = "test-support")]
    STATIC_SPELL_TAX_ROWS.set(STATIC_SPELL_TAX_ROWS.get().saturating_add(_rows));
}

#[cfg(feature = "test-support")]
impl Game {
    pub fn take_static_spell_tax_rows() -> usize {
        STATIC_SPELL_TAX_ROWS.replace(0)
    }

    pub fn take_source_departure_witness_rows() -> usize {
        SOURCE_DEPARTURE_WITNESS_ROWS.replace(0)
    }

    pub fn take_cast_timing_provider_rows() -> usize {
        CAST_TIMING_PROVIDER_ROWS.replace(0)
    }

    pub fn take_stack_spell_batch_rows() -> usize {
        STACK_SPELL_BATCH_ROWS.replace(0)
    }

    pub fn take_departure_observer_rows() -> usize {
        DEPARTURE_OBSERVER_ROWS.replace(0)
    }

    pub fn take_control_attachment_visits() -> usize {
        CONTROL_ATTACHMENT_VISITS.replace(0)
    }

    pub fn take_control_batch_rows() -> usize {
        CONTROL_BATCH_ROWS.replace(0)
    }

    pub fn take_library_bottom_slot_moves() -> usize {
        LIBRARY_BOTTOM_SLOT_MOVES.replace(0)
    }

    pub fn take_damage_batch_key_comparisons() -> usize {
        DAMAGE_BATCH_KEY_COMPARISONS.replace(0)
    }

    pub fn take_damage_redirection_suffix_rows() -> usize {
        DAMAGE_REDIRECTION_SUFFIX_ROWS.replace(0)
    }

    pub fn take_damage_prohibition_provider_rows() -> usize {
        DAMAGE_PROHIBITION_PROVIDER_ROWS.replace(0)
    }

    pub fn take_flying_attack_provider_rows() -> usize {
        FLYING_ATTACK_PROVIDER_ROWS.replace(0)
    }

    pub fn take_source_conditional_keyword_rows() -> usize {
        SOURCE_CONDITIONAL_KEYWORD_ROWS.replace(0)
    }

    pub fn take_layer_six_dependency_rows() -> usize {
        LAYER_SIX_DEPENDENCY_ROWS.replace(0)
    }

    pub fn take_enchanted_player_entry_previews() -> usize {
        ENCHANTED_PLAYER_ENTRY_PREVIEWS.replace(0)
    }

    pub fn take_enchanted_player_layer_rows() -> usize {
        ENCHANTED_PLAYER_LAYER_ROWS.replace(0)
    }

    pub fn take_land_nonmana_rows() -> usize {
        LAND_NONMANA_ROWS.replace(0)
    }
    pub fn take_relation_reads() -> usize {
        RELATION_READS.replace(0)
    }
    pub fn take_entry_history_rows() -> usize {
        ENTRY_HISTORY_ROWS.replace(0)
    }
    pub fn take_choice_checks() -> usize {
        CHOICE_CHECKS.replace(0)
    }
}

#[cfg(feature = "test-support")]
impl Game {
    // Exercise the real handoff path without building an enormous board.
    pub fn limit_next_legality_check(maximum: usize) {
        TEST_LIMIT.set(Some(maximum));
    }
}

// Work accounting is on the hot path for every point read. Borrow the
// thread's counter once per debit, even when a query needs many reads.
#[inline]
pub(super) fn damage_batch_key_comparison() {
    charge(1);
    #[cfg(feature = "test-support")]
    DAMAGE_BATCH_KEY_COMPARISONS.set(DAMAGE_BATCH_KEY_COMPARISONS.get().saturating_add(1));
}

#[inline]
pub(super) fn damage_redirection_suffix_rows(_count: usize) {
    #[cfg(feature = "test-support")]
    DAMAGE_REDIRECTION_SUFFIX_ROWS.set(DAMAGE_REDIRECTION_SUFFIX_ROWS.get().saturating_add(_count));
}

#[inline]
pub(super) fn damage_prohibition_provider_row() {
    #[cfg(feature = "test-support")]
    DAMAGE_PROHIBITION_PROVIDER_ROWS.set(DAMAGE_PROHIBITION_PROVIDER_ROWS.get().saturating_add(1));
}

#[cfg(feature = "test-support")]
pub(super) fn flying_attack_provider_row() {
    FLYING_ATTACK_PROVIDER_ROWS.set(FLYING_ATTACK_PROVIDER_ROWS.get() + 1);
}

#[inline]
pub(super) fn source_conditional_keyword_row() {
    #[cfg(feature = "test-support")]
    SOURCE_CONDITIONAL_KEYWORD_ROWS.set(SOURCE_CONDITIONAL_KEYWORD_ROWS.get() + 1);
}

#[inline]
pub(super) fn layer_six_dependency_rows(_count: usize) {
    #[cfg(feature = "test-support")]
    LAYER_SIX_DEPENDENCY_ROWS.set(LAYER_SIX_DEPENDENCY_ROWS.get().saturating_add(_count));
}

#[inline]
pub(super) fn enchanted_player_entry_preview() {
    #[cfg(feature = "test-support")]
    ENCHANTED_PLAYER_ENTRY_PREVIEWS.set(ENCHANTED_PLAYER_ENTRY_PREVIEWS.get().saturating_add(1));
}

#[inline]
pub(super) fn enchanted_player_layer_rows(_count: usize) {
    #[cfg(feature = "test-support")]
    ENCHANTED_PLAYER_LAYER_ROWS.set(ENCHANTED_PLAYER_LAYER_ROWS.get().saturating_add(_count));
}

#[inline]
pub(super) fn land_nonmana_rows(_count: usize) {
    #[cfg(feature = "test-support")]
    LAND_NONMANA_ROWS.set(LAND_NONMANA_ROWS.get().saturating_add(_count));
}
#[inline]
pub(crate) fn charge(amount: usize) {
    if amount == 0 {
        return;
    }
    LEFT.with(|meter| {
        if let Some(left) = meter.get() {
            let Some(rest) = left.checked_sub(amount) else {
                exhausted(meter);
            };
            meter.set(Some(rest));
        }
    });
}

#[cold]
fn exhausted(meter: &Cell<Option<usize>>) -> ! {
    // Drop and restore paths may themselves read shared rows.
    meter.set(None);
    std::panic::resume_unwind(Box::new(Manual));
}

/// Stop a listing after a fixed number of expensive witnesses. Raw proposals
/// identify their own exact candidate and are checked separately.
pub(super) fn remaining_actions_manual() -> ! {
    LEFT.with(exhausted)
}

// Sparse scratch tables grow only when a key first occurs. Charge
// the newly initialized rows, preserving amortized linear growth.
#[inline]
pub(super) fn grow_with<T>(rows: &mut Vec<T>, len: usize, make: impl FnMut() -> T) {
    if len > rows.len() {
        charge(len - rows.len());
        rows.resize_with(len, make);
    }
}

// Initializing an auxiliary table costs a pass even when the first
// candidate fails. Reserve it before allocation, including on branches
// where none of the entries will be read.
#[inline]
pub(crate) fn table<T: Clone>(value: T, len: usize) -> Vec<T> {
    charge(len);
    vec![value; len]
}

#[inline]
pub(super) fn product(a: usize, b: usize) {
    charge(a.saturating_mul(b));
}

#[inline]
pub(super) fn rows<T>(rows: &[T]) -> &[T] {
    charge(rows.len());
    rows
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    // Optional candidate lists and finish hints are legality queries too.
    // Keep their work bounded when read independently of the action menu.
    pub(super) fn choice_hint<T: Default>(&self, read: impl FnOnce() -> T) -> T {
        // A hint is optional. A missing prerequisite must not expose a partial
        // answer or let a failure escape a stand-alone read.
        transaction::advisory(|| self.check_work(|| ability_evaluation::during_visit(self, read)))
            .ok()
            .flatten()
            .unwrap_or_default()
    }

    pub(super) fn check_work<T>(&self, check: impl FnOnce() -> T) -> Option<T> {
        if LEFT.get().is_some() {
            return Some(check());
        }
        // Only counts, including both players' public mana lots. Never
        // inspect the identity of a hidden card to set an allowance.
        let records = self
            .state
            .objects
            .len()
            .saturating_add(self.state.stack.len())
            .saturating_add(self.mana_lots(Player::P0).len())
            .saturating_add(self.mana_lots(Player::P1).len());
        let extra = match self.state.pending {
            // A nested producer must also prove the enclosing payment can
            // finish while its counter amount or color allocation is open.
            Pending::SourceCounterAmount { .. } | Pending::EffectMana { .. }
                if self
                    .state
                    .announcing
                    .as_ref()
                    .and_then(|a| a.mana_output.as_ref())
                    .is_some_and(|output| {
                        self.state.mana_announcement_stack.is_some() || output.resume.is_some()
                    }) =>
            {
                PAYMENT_TABLE
            }
            Pending::PayCosts { .. }
            | Pending::ResolutionMana { .. }
            | Pending::PlotPayment { .. }
            | Pending::FaceUpPayment { .. }
            | Pending::RoomUnlockPayment { .. }
            | Pending::CompanionPayment { .. }
            | Pending::AttackPayment { .. }
            | Pending::BlockPayment { .. } => PAYMENT_TABLE,
            _ => 0,
        };
        let limit = (FIXED + extra).saturating_add(PER_RECORD.saturating_mul(records));
        #[cfg(feature = "test-support")]
        let limit = limit.min(TEST_LIMIT.take().unwrap_or(usize::MAX));
        struct Reset;
        impl Drop for Reset {
            fn drop(&mut self) {
                LEFT.set(None);
            }
        }
        let _reset = Reset;
        LEFT.set(Some(limit));
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(check)) {
            Ok(value) => Some(value),
            Err(reason) if reason.is::<Manual>() => None,
            Err(reason) => std::panic::resume_unwind(reason),
        }
    }
}
