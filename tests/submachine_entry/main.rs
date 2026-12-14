//! Tests of a parent that enters the child of a submachine state through an
//! entry point of the child.
//!
//! The parent and the children are written by hand with the public items of the
//! library. Every behavior of the machines writes its name to the context, so
//! each test compares the complete trace of a step.

mod inner;
mod middle;
mod results;
mod top;
mod trace;

use sotu::blocking::{StateMachine, Uninitialized};
use sotu::{Failure, Response};

use top::{Input, Top};

/// The trace of a step. It is also the context of the machines.
type Log = Vec<&'static str>;

/// The result of one event, and the trace.
type Step = (Result<Response<Top>, Failure<Top>>, Log);

/// Initializes `top` and returns it with the trace of the initial transition.
fn init(top: Top) -> (StateMachine<Top>, Log) {
    let mut trace = Vec::new();
    let machine = match Uninitialized::new(top).try_init(&mut trace) {
        Ok(machine) => machine,
        Err(failure) => panic!("the initial transition failed with {:?}", failure.error),
    };

    (machine, trace)
}

/// Sends `event` to `machine` and returns the result with the trace of the
/// step.
fn send(machine: &mut StateMachine<Top>, event: Input) -> Step {
    let mut trace = Vec::new();
    let result = machine.handle(event, &mut trace);

    (result, trace)
}

/// Sends `event` to `machine` and returns the trace of the step. The step
/// returns a response that is not a failure.
fn run(machine: &mut StateMachine<Top>, event: Input) -> Log {
    let (result, trace) = send(machine, event);

    assert!(result.is_ok(), "the step failed: {result:?}");

    trace
}
