//! A shared work allowance across nested, read-only rules queries.
//!
//! Charge inputs before scanning shared tables or building dependency
//! products. A raw check never gets credit for rejected candidates or
//! hypothetical actions. This backstop complements the design limits on
//! each algorithm. No gameplay decision depends on time or machine speed.
use super::*;
use std::cell::Cell;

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

// Some callback chains have only bool as their return channel. "No" would
// become "yes" under negation. Leave the whole check before answering it,
// just like a manual handoff during auto-tap. Catch no other signal.
struct Manual;

#[cfg(feature = "test-support")]
thread_local! {
    static TEST_LIMIT: Cell<Option<usize>> = const { Cell::new(None) };
}

#[cfg(feature = "test-support")]
impl Game {
    // Exercise the real handoff path without building an enormous board.
    pub fn limit_next_legality_check(maximum: usize) {
        TEST_LIMIT.set(Some(maximum));
    }
}

#[inline]
pub(crate) fn charge(amount: usize) {
    if let Some(left) = LEFT.get() {
        let Some(rest) = left.checked_sub(amount) else {
            // Drop and restore paths may themselves read shared rows.
            LEFT.set(None);
            std::panic::resume_unwind(Box::new(Manual));
        };
        LEFT.set(Some(rest));
    }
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

impl Game {
    // Optional candidate lists and finish hints are legality queries too.
    // Keep their work bounded when read independently of the action menu.
    pub(super) fn choice_hint<T: Default>(&self, read: impl FnOnce() -> T) -> T {
        self.check_work(|| ability_evaluation::during_visit(self, read))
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
