//! Runs the awaitable wrappers of a generated machine as plain functions that
//! return the result and the trace of a step.
//!
//! Each function polls the future of the wrapper until it completes. The
//! functions have the names and the results of the functions of the blocking
//! rig, so that the same scenario files run on both.

use core::fmt::Debug;
use core::future::Future;
use core::pin::pin;
use core::task::{Context, Poll, Waker};

pub(crate) use sotu::awaitable::StateMachine;
use sotu::awaitable::{Behavior, Uninitialized};
use sotu::{Failure, Response};

use crate::Trace;

/// The result of one event and the trace of its step.
pub(crate) type Step<M> = (Result<Response<M>, Failure<M>>, Trace);

/// Polls `future` until it completes and returns its output.
fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());

    loop {
        if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
            return output;
        }
    }
}

/// Initializes `machine` and returns it with the trace of the initial
/// transition.
pub(crate) fn init<M>(machine: M) -> (StateMachine<M>, Trace)
where
    M: for<'ctx> Behavior<Context<'ctx, 'ctx> = Trace>,
    M::Error: Debug,
{
    let mut trace = Vec::new();
    let machine = match block_on(Uninitialized::new(machine).try_init(&mut trace)) {
        Ok(machine) => machine,
        Err(failure) => panic!("the initial transition failed with {:?}", failure.error),
    };

    (machine, trace)
}

/// Sends `event` to `machine` and returns the result with the trace of the
/// step.
pub(crate) fn send<M>(machine: &mut StateMachine<M>, event: M::Event) -> Step<M>
where
    M: for<'ctx> Behavior<Context<'ctx, 'ctx> = Trace>,
{
    let mut trace = Vec::new();
    let result = block_on(machine.handle(event, &mut trace));

    (result, trace)
}

/// Sends `event` to `machine` and returns the trace of the step. The step
/// returns a response that is not a failure.
pub(crate) fn run<M>(machine: &mut StateMachine<M>, event: M::Event) -> Trace
where
    M: for<'ctx> Behavior<Context<'ctx, 'ctx> = Trace>,
    Result<Response<M>, Failure<M>>: Debug,
{
    let (result, trace) = send(machine, event);

    assert!(result.is_ok(), "the step failed: {result:?}");

    trace
}

/// Resets `machine` and returns the trace of the reset.
pub(crate) fn reset<M>(machine: &mut StateMachine<M>) -> Trace
where
    M: for<'ctx> Behavior<Context<'ctx, 'ctx> = Trace>,
    M::Error: Debug,
{
    let mut trace = Vec::new();
    let result = block_on(machine.try_reset(&mut trace));

    assert!(result.is_ok(), "the reset failed: {result:?}");

    trace
}
