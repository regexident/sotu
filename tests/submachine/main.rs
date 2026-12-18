//! Tests of a parent machine that runs a child machine in submachine states.
//!
//! The parent and the child in this suite are written by hand with the public
//! items of the library, so the tests show that the public items are enough.
//! Every behavior of the two machines writes its name to the context, so each
//! test compares the complete trace of a step.

mod child;
mod completion;
mod completion_failures;
mod dispatch;
mod entry_results;
mod failures;
mod ill_formed;
mod lifecycle;
mod nested;
mod parent;
mod priority;
mod termination;

use sotu::blocking::{StateMachine, Uninitialized};
use sotu::{Failure, Response};

use parent::{Input, Parent};

/// The trace of a step. It is also the context of the machines.
type Trace = Vec<&'static str>;

/// The result of one event and the trace of its step.
type Step = (Result<Response<Parent>, Failure<Parent>>, Trace);

/// Initializes `parent` and returns it with the trace of the initial
/// transition.
fn init(parent: Parent) -> (StateMachine<Parent>, Trace) {
    let mut trace = Vec::new();
    let machine = match Uninitialized::new(parent).try_init(&mut trace) {
        Ok(machine) => machine,
        Err(failure) => panic!("the initial transition failed with {:?}", failure.error),
    };

    (machine, trace)
}

/// Sends `event` to `machine` and returns the result with the trace of the
/// step.
fn send(machine: &mut StateMachine<Parent>, event: Input) -> Step {
    let mut trace = Vec::new();
    let result = machine.handle(event, &mut trace);

    (result, trace)
}

/// Sends `event` to `machine` and returns the trace of the step. The step
/// returns a response that is not a failure.
fn run(machine: &mut StateMachine<Parent>, event: Input) -> Trace {
    let (result, trace) = send(machine, event);

    assert!(result.is_ok(), "the step failed: {result:?}");

    trace
}

/// Resets `machine` and returns the trace of the reset.
fn reset(machine: &mut StateMachine<Parent>) -> Trace {
    let mut trace = Vec::new();
    let result = machine.try_reset(&mut trace);

    assert!(result.is_ok(), "the reset failed: {result:?}");

    trace
}
