//! Test support that makes behaviors suspend and polls a future by hand.
//!
//! The number of suspensions of each behavior call is a property of the
//! current thread, so that a scenario test does not need a parameter for it. A
//! test thread starts with no suspension. [`block_on`] sets the number for the
//! duration of one poll loop.

use core::cell::Cell;
use core::future::Future;
use core::pin::{Pin, pin};
use core::task::{Context, Poll, Waker};

std::thread_local! {
    static SUSPENSIONS: Cell<usize> = const { Cell::new(0) };
}

/// A future that returns [`Poll::Pending`] a fixed number of times and then
/// completes.
pub(super) struct Suspend {
    remaining: usize,
}

impl Future for Suspend {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<()> {
        if self.remaining == 0 {
            return Poll::Ready(());
        }

        self.remaining -= 1;
        context.waker().wake_by_ref();

        Poll::Pending
    }
}

/// Returns a future that suspends as often as the thread asks.
pub(super) fn suspend() -> Suspend {
    Suspend {
        remaining: SUSPENSIONS.get(),
    }
}

/// Sets the number of suspensions of each behavior call on this thread.
pub(super) fn set_suspensions(count: usize) {
    SUSPENSIONS.set(count);
}

/// Polls `future` until it completes, and returns its output with the number
/// of polls that returned [`Poll::Pending`].
pub(super) fn poll_counting<F: Future>(future: F) -> (F::Output, usize) {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    let mut pending = 0;

    loop {
        match future.as_mut().poll(&mut context) {
            Poll::Ready(output) => return (output, pending),
            Poll::Pending => pending += 1,
        }
    }
}

/// Polls `future` until it completes and returns its output, with each
/// behavior call suspending `suspensions` times.
pub(super) fn block_on<F: Future>(suspensions: usize, future: F) -> F::Output {
    set_suspensions(suspensions);

    poll_counting(future).0
}
