//! Tests of the mode that `#[state_machine]` chooses from the functions of the
//! `impl` block.
//!
//! The futures run on a loop that polls them with a waker that does nothing. The
//! loop counts the polls that return `Pending`, which is the number of
//! suspensions of the step. The crate denies warnings and missing
//! documentation, because a user crate can deny the same lints for the code
//! that the macro generates.

#![cfg(feature = "macros")]
#![deny(warnings, missing_docs, clippy::all)]

use core::future::Future;
use core::pin::{Pin, pin};
use core::task::{Context as TaskContext, Poll, Waker};

use sotu::prelude::*;

// MARK: Support

/// A future that returns `Pending` a fixed number of times and then completes.
struct Pause(usize);

impl Future for Pause {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, context: &mut TaskContext<'_>) -> Poll<()> {
        if self.0 == 0 {
            return Poll::Ready(());
        }

        self.0 -= 1;
        context.waker().wake_by_ref();

        Poll::Pending
    }
}

/// Polls `future` until it completes. The result is its output and the number
/// of polls that returned `Pending`.
fn block_on<F: Future>(future: F) -> (F::Output, usize) {
    let mut future = pin!(future);
    let mut context = TaskContext::from_waker(Waker::noop());
    let mut suspensions = 0;

    loop {
        match future.as_mut().poll(&mut context) {
            Poll::Ready(output) => return (output, suspensions),
            Poll::Pending => suspensions += 1,
        }
    }
}

/// The events of the machines.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Signal {
    /// Moves a machine from rest to work.
    Press,
    /// Sends a machine to rest or to a failing state.
    Hold,
    /// Moves a machine back one step.
    Release,
}

// MARK: Ordinary methods

/// A machine whose only `async fn` is an ordinary method.
mod quiet {
    use super::*;

    pub struct Quiet;

    #[state_machine(initial = State::Still, event = signal: Signal)]
    impl Quiet {
        #[state]
        fn still(signal: &Signal) -> Outcome<Self> {
            match signal {
                Signal::Press | Signal::Hold | Signal::Release => Unhandled,
            }
        }

        pub async fn settle(&self) -> u8 {
            Pause(1).await;

            7
        }
    }
}

// The method is no handler, no behavior and no effect function, so that the
// engine never calls it. The machine stays blocking, and its `init` returns the
// machine without a future.
#[test]
fn async_method_that_no_key_names_leaves_the_machine_blocking() {
    use quiet::Quiet;

    let machine: sotu::blocking::StateMachine<Quiet> = Quiet.state_machine().init(&mut ());

    assert_eq!(block_on(Quiet.settle()), (7, 1));
    assert!(machine.state().is_some());
}
