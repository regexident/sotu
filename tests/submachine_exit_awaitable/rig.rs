//! The wrappers of the awaitable root machine as plain functions.
//!
//! The scenario tests of the blocking root machine call a step as a function
//! that returns the result and the trace. The functions of this module have the
//! same names and results, and each of them polls the future of the wrapper
//! until it completes.

use sotu::awaitable::{StateMachine, Uninitialized};
use sotu::{Failure, Response};

use super::root::Root;
use crate::Log;
use crate::leaver::Event;
use crate::pending::block_on;

/// The result of one event, and the trace.
pub type Step = (Result<Response<Root>, Failure<Root>>, Log);

/// Initializes `root` and returns it with the trace of the initial transition.
pub fn init(root: Root) -> (StateMachine<Root>, Log) {
    let mut trace = Vec::new();
    let machine = match block_on(Uninitialized::new(root).try_init(&mut trace)) {
        Ok(machine) => machine,
        Err(failure) => panic!("the initial transition failed with {:?}", failure.error),
    };

    (machine, trace)
}

/// Sends `event` to `machine` and returns the result with the trace of the
/// step.
pub fn send(machine: &mut StateMachine<Root>, event: Event) -> Step {
    let mut trace = Vec::new();
    let result = block_on(machine.handle(event, &mut trace));

    (result, trace)
}
