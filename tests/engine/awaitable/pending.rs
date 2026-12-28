//! Test support that sets how often the behaviors suspend.
//!
//! The number of suspensions of each behavior call is a property of the
//! current thread, so that a scenario test does not need a parameter for it. A
//! test thread starts with no suspension. [`block_on`] sets the number for the
//! duration of one poll loop.

use core::cell::Cell;
use core::future::Future;

use crate::common::{self, Pause};

std::thread_local! {
    static SUSPENSIONS: Cell<usize> = const { Cell::new(0) };
}

/// Returns a future that suspends as often as the thread asks.
pub(super) fn suspend() -> Pause {
    Pause::times(SUSPENSIONS.get())
}

/// Sets the number of suspensions of each behavior call on this thread.
pub(super) fn set_suspensions(count: usize) {
    SUSPENSIONS.set(count);
}

/// Polls `future` until it completes and returns its output, with each
/// behavior call suspending `suspensions` times.
pub(super) fn block_on<F: Future>(suspensions: usize, future: F) -> F::Output {
    set_suspensions(suspensions);

    common::block_on(future)
}
