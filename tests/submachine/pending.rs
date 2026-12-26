//! Support that makes behaviors suspend and polls a future by hand.

use core::future::Future;
use core::pin::{Pin, pin};
use core::task::{Context, Poll, Waker};

/// A future that returns [`Poll::Pending`] once and then completes.
pub struct Suspend {
    suspended: bool,
}

impl Future for Suspend {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<()> {
        if self.suspended {
            return Poll::Ready(());
        }

        self.suspended = true;
        context.waker().wake_by_ref();

        Poll::Pending
    }
}

/// Returns a future that suspends once. A function of an awaitable test machine
/// writes its trace entries, if it has any, and then awaits the future. A call
/// is therefore in the trace before it suspends.
pub fn suspend() -> Suspend {
    Suspend { suspended: false }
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
