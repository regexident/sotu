//! Runs the awaitable wrappers of the washer and of the dryer as plain
//! functions that return the result and the trace of a step.
//!
//! Each function polls the future of the wrapper until it completes. The
//! functions have the names and the results of the functions of the blocking
//! rig, so that the same scenario files run on both.

use core::future::Future;
use core::pin::pin;
use core::task::{Context, Poll, Waker};

pub(crate) use sotu::awaitable::StateMachine;
use sotu::awaitable::Uninitialized;
use sotu::{Failure, Response};

use super::bay::{self, Bay};
use super::dryer::{self, Dryer};
use super::signal::Trace;
use super::washer::{self, Washer};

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

/// Initializes `washer` and returns it with the trace of the initial
/// transition.
pub(crate) fn init(washer: Washer) -> (StateMachine<Washer>, Trace) {
    let mut trace = Vec::new();
    let machine = match block_on(Uninitialized::new(washer).try_init(&mut trace)) {
        Ok(machine) => machine,
        Err(failure) => panic!("the initial transition failed with {:?}", failure.error),
    };

    (machine, trace)
}

/// Sends `event` to `machine` and returns the result with the trace of the
/// step.
pub(crate) fn send(machine: &mut StateMachine<Washer>, event: washer::Input) -> Step<Washer> {
    let mut trace = Vec::new();
    let result = block_on(machine.handle(event, &mut trace));

    (result, trace)
}

/// Sends `event` to `machine` and returns the trace of the step. The step
/// returns a response that is not a failure.
pub(crate) fn run(machine: &mut StateMachine<Washer>, event: washer::Input) -> Trace {
    let (result, trace) = send(machine, event);

    assert!(result.is_ok(), "the step failed: {result:?}");

    trace
}

/// Initializes `bay` and returns it with the trace of the initial transition.
pub(crate) fn init_bay(bay: Bay) -> (StateMachine<Bay>, Trace) {
    let mut trace = Vec::new();
    let machine = match block_on(Uninitialized::new(bay).try_init(&mut trace)) {
        Ok(machine) => machine,
        Err(failure) => panic!("the initial transition failed with {:?}", failure.error),
    };

    (machine, trace)
}

/// Sends `event` to `machine` and returns the result with the trace of the
/// step.
pub(crate) fn send_bay(machine: &mut StateMachine<Bay>, event: bay::Input) -> Step<Bay> {
    let mut trace = Vec::new();
    let result = block_on(machine.handle(event, &mut trace));

    (result, trace)
}

/// Sends `event` to `machine` and returns the trace of the step. The step
/// returns a response that is not a failure.
pub(crate) fn run_bay(machine: &mut StateMachine<Bay>, event: bay::Input) -> Trace {
    let (result, trace) = send_bay(machine, event);

    assert!(result.is_ok(), "the step failed: {result:?}");

    trace
}

/// Resets `machine` and returns the trace of the reset.
pub(crate) fn reset_bay(machine: &mut StateMachine<Bay>) -> Trace {
    let mut trace = Vec::new();
    let result = block_on(machine.try_reset(&mut trace));

    assert!(result.is_ok(), "the reset failed: {result:?}");

    trace
}

/// Initializes `dryer`.
pub(crate) fn init_dryer(dryer: Dryer) -> StateMachine<Dryer> {
    let mut trace = Vec::new();

    match block_on(Uninitialized::new(dryer).try_init(&mut trace)) {
        Ok(machine) => machine,
        Err(failure) => panic!("the initial transition failed with {:?}", failure.error),
    }
}

/// Sends `event` to `machine` and returns the result with the trace of the
/// step.
pub(crate) fn send_dryer(machine: &mut StateMachine<Dryer>, event: dryer::Input) -> Step<Dryer> {
    let mut trace = Vec::new();
    let result = block_on(machine.handle(event, &mut trace));

    (result, trace)
}
