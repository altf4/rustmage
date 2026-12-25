//! Failure paths shared by action callbacks and bounded read-only projections.
//!
//! A nested effect cannot return early after taking an owned continuation or
//! spending a cost. Like numeric capacity and replacement choices, it leaves
//! the callback stack with a private payload. Only the owning transaction can
//! restore the entire checkpoint. Never put private game data in the reason.
use super::{Announcement, CapacitySignal, Error, Resolution, SpellView, State};

struct Abort(&'static str);

#[cold]
pub(super) fn abort(reason: &'static str) -> ! {
    std::panic::resume_unwind(Box::new(Abort(reason)))
}

pub(super) trait Rollback<T> {
    fn or_rollback(self, reason: &'static str) -> T;
}

impl<T> Rollback<T> for Option<T> {
    #[inline]
    fn or_rollback(self, reason: &'static str) -> T {
        match self {
            Some(value) => value,
            None => abort(reason),
        }
    }
}

// An infallible, stand-alone menu or hint may decline to supply a value.
// Nested reads must let their owner reject the action or evidence instead.
// The guard is thread-local so an unrelated game's checks cannot interfere.
std::thread_local! {
    static CHECKED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

pub(super) fn capture<T>(run: impl FnOnce() -> T) -> std::thread::Result<T> {
    struct Restore(bool);
    impl Drop for Restore {
        fn drop(&mut self) {
            CHECKED.set(self.0);
        }
    }
    let _restore = Restore(CHECKED.replace(true));
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(run))
}

/// Only private engine failures become errors. Pass suspended choices, work
/// limit handoffs, and unrelated panics back to their respective owners.
pub(super) fn recover(payload: Box<dyn std::any::Any + Send>) -> Error {
    match payload.downcast::<Abort>() {
        Ok(failure) => Error::InvalidState(failure.0),
        Err(payload) => match payload.downcast::<CapacitySignal>() {
            Ok(signal) => Error::CapacityExceeded(signal.0),
            Err(payload) => std::panic::resume_unwind(payload),
        },
    }
}

pub(super) fn attempt<T>(run: impl FnOnce() -> T) -> Result<T, Error> {
    capture(run).map_err(recover)
}

pub(super) fn advisory<T>(read: impl FnOnce() -> T) -> Result<T, Error> {
    if CHECKED.get() {
        Ok(read())
    } else {
        attempt(read)
    }
}

/// A legacy view can omit a missing detail. Checked views must reject it
/// before recording any incomplete information as evidence.
pub(super) fn metadata<T>(value: Option<T>, reason: &'static str) -> Option<T> {
    if value.is_none() && CHECKED.get() {
        abort(reason);
    }
    value
}

impl State {
    pub(super) fn active_resolution(&self) -> &Resolution {
        self.resolving.as_ref().or_rollback("active resolution")
    }

    pub(super) fn active_resolution_mut(&mut self) -> &mut Resolution {
        self.resolving.as_mut().or_rollback("active resolution")
    }

    pub(super) fn active_announcement(&self) -> &Announcement {
        self.announcing.as_ref().or_rollback("active announcement")
    }

    pub(super) fn active_announcement_mut(&mut self) -> &mut Announcement {
        self.announcing.as_mut().or_rollback("active announcement")
    }

    pub(super) fn pending_trigger_mut(&mut self) -> &mut SpellView {
        self.pending_triggers
            .last_mut()
            .or_rollback("pending trigger")
    }
}
