//! The wrappers of the root machine as plain functions.
//!
//! The scenario files call a step as a function that returns the result and the
//! trace. The scenario files of the awaitable parent use functions with the same
//! names and results.

use sotu::blocking::{StateMachine, Uninitialized};
use sotu::{Failure, Response};

use super::root::Root;
use crate::Log;
use crate::leaver::Event;

/// The result of one event, and the trace.
pub type Step = (Result<Response<Root>, Failure<Root>>, Log);

/// Initializes `root` and returns it with the trace of the initial transition.
pub fn init(root: Root) -> (StateMachine<Root>, Log) {
    let mut trace = Vec::new();
    let machine = match Uninitialized::new(root).try_init(&mut trace) {
        Ok(machine) => machine,
        Err(failure) => panic!("the initial transition failed with {:?}", failure.error),
    };

    (machine, trace)
}

/// Sends `event` to `machine` and returns the result with the trace of the
/// step.
pub fn send(machine: &mut StateMachine<Root>, event: Event) -> Step {
    let mut trace = Vec::new();
    let result = machine.handle(event, &mut trace);

    (result, trace)
}
