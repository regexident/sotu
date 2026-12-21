//! The wrappers of the awaitable parent as plain functions.
//!
//! The scenario tests of the blocking parent call a step as a function that
//! returns the result and the trace. The functions of this module have the same
//! names and results, and each of them polls the future of the wrapper until it
//! completes.

use sotu::awaitable::Uninitialized;
pub use sotu::awaitable::StateMachine;
use sotu::{Failure, Response};

use super::top::{Input, Top};
use crate::Log;
use crate::pending::block_on;

/// The result of one event, and the trace.
pub type Step = (Result<Response<Top>, Failure<Top>>, Log);

/// Initializes `top` and returns it with the trace of the initial transition.
pub fn init(top: Top) -> (StateMachine<Top>, Log) {
    let mut trace = Vec::new();
    let machine = match block_on(Uninitialized::new(top).try_init(&mut trace)) {
        Ok(machine) => machine,
        Err(failure) => panic!("the initial transition failed with {:?}", failure.error),
    };

    (machine, trace)
}

/// Sends `event` to `machine` and returns the result with the trace of the
/// step.
pub fn send(machine: &mut StateMachine<Top>, event: Input) -> Step {
    let mut trace = Vec::new();
    let result = block_on(machine.handle(event, &mut trace));

    (result, trace)
}

/// Sends `event` to `machine` and returns the trace of the step. The step
/// returns a response that is not a failure.
pub fn run(machine: &mut StateMachine<Top>, event: Input) -> Log {
    let (result, trace) = send(machine, event);

    assert!(result.is_ok(), "the step failed: {result:?}");

    trace
}
