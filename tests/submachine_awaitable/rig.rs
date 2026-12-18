//! The wrappers of the awaitable parent as plain functions.
//!
//! The scenario tests of the blocking parent call a step as a function that
//! returns the result and the trace. The functions of this module have the same
//! names and results, and each of them polls the future of the wrapper until it
//! completes.

pub use sotu::awaitable::StateMachine;
use sotu::awaitable::Uninitialized;
use sotu::{Failure, Response};

use super::parent::{Input, Parent};
use crate::pending::block_on;

/// The trace of a step. It is also the context of the machines.
pub type Trace = Vec<&'static str>;

/// The result of one event and the trace of its step.
pub type Step = (Result<Response<Parent>, Failure<Parent>>, Trace);

/// Initializes `parent` and returns it with the trace of the initial
/// transition.
pub fn init(parent: Parent) -> (StateMachine<Parent>, Trace) {
    let mut trace = Vec::new();
    let machine = match block_on(Uninitialized::new(parent).try_init(&mut trace)) {
        Ok(machine) => machine,
        Err(failure) => panic!("the initial transition failed with {:?}", failure.error),
    };

    (machine, trace)
}

/// Sends `event` to `machine` and returns the result with the trace of the
/// step.
pub fn send(machine: &mut StateMachine<Parent>, event: Input) -> Step {
    let mut trace = Vec::new();
    let result = block_on(machine.handle(event, &mut trace));

    (result, trace)
}

/// Sends `event` to `machine` and returns the trace of the step. The step
/// returns a response that is not a failure.
pub fn run(machine: &mut StateMachine<Parent>, event: Input) -> Trace {
    let (result, trace) = send(machine, event);

    assert!(result.is_ok(), "the step failed: {result:?}");

    trace
}

/// Resets `machine` and returns the trace of the reset.
pub fn reset(machine: &mut StateMachine<Parent>) -> Trace {
    let mut trace = Vec::new();
    let result = block_on(machine.try_reset(&mut trace));

    assert!(result.is_ok(), "the reset failed: {result:?}");

    trace
}
