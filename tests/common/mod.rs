//! Support that several test crates share: a future that suspends, and the
//! functions that poll a future by hand.
//!
//! The module is a directory with a `mod.rs` file because a file in "tests/"
//! next to the test crates would build as a test crate of its own.

use core::future::Future;
use core::pin::{Pin, pin};
use core::task::{Context, Poll, Waker};

/// A future that returns [`Poll::Pending`] a fixed number of times and then
/// completes.
pub struct Pause {
    remaining: usize,
}

impl Pause {
    /// Returns a future that suspends `count` times.
    pub const fn times(count: usize) -> Self {
        Self { remaining: count }
    }
}

impl Future for Pause {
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

/// Polls `future` until it completes, and returns its output with the number of
/// polls that returned [`Poll::Pending`].
pub fn poll_counting<F: Future>(future: F) -> (F::Output, usize) {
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

/// Polls `future` until it completes and returns its output.
pub fn block_on<F: Future>(future: F) -> F::Output {
    poll_counting(future).0
}
