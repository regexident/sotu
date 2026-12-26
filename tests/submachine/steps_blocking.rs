//! Runs the blocking wrappers of a machine as plain functions that return the
//! result and the trace of a step.
//!
//! The functions work for each machine whose context is the trace. They do not
//! need the feature `macros`, so hand-written machines can use them.

use core::fmt::Debug;

pub(crate) use sotu::blocking::StateMachine;
use sotu::blocking::{Behavior, Uninitialized};
use sotu::{Failure, Response};

use crate::Trace;

/// The result of one event and the trace of its step.
pub(crate) type Step<M> = (Result<Response<M>, Failure<M>>, Trace);

/// Initializes `machine` and returns it with the trace of the initial
/// transition.
pub(crate) fn init<M>(machine: M) -> (StateMachine<M>, Trace)
where
    M: for<'ctx> Behavior<Context<'ctx, 'ctx> = Trace>,
    M::Error: Debug,
{
    let mut trace = Vec::new();
    let machine = match Uninitialized::new(machine).try_init(&mut trace) {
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
    let result = machine.handle(event, &mut trace);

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
// Only the scenarios of the generated machines reset a machine.
#[cfg(feature = "macros")]
pub(crate) fn reset<M>(machine: &mut StateMachine<M>) -> Trace
where
    M: for<'ctx> Behavior<Context<'ctx, 'ctx> = Trace>,
    M::Error: Debug,
{
    let mut trace = Vec::new();
    let result = machine.try_reset(&mut trace);

    assert!(result.is_ok(), "the reset failed: {result:?}");

    trace
}
