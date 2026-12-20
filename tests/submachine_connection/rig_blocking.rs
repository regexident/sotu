//! Runs the blocking wrappers of the machines as plain functions that return
//! the result and the trace of a step.

pub(crate) use sotu::blocking::StateMachine;
use sotu::blocking::Uninitialized;
use sotu::{Failure, Response};

use super::hall::{self, Hall};
use super::pier::{self, Pier};
use super::tower::{self, Tower};
use super::washer::{self, Washer};
use crate::signal::Trace;

/// The result of one event and the trace of its step.
pub(crate) type Step<M> = (Result<Response<M>, Failure<M>>, Trace);

/// Initializes `hall` and returns it with the trace of the initial transition.
pub(crate) fn init_hall(hall: Hall) -> (StateMachine<Hall>, Trace) {
    let mut trace = Vec::new();
    let machine = match Uninitialized::new(hall).try_init(&mut trace) {
        Ok(machine) => machine,
        Err(failure) => panic!("the initial transition failed with {:?}", failure.error),
    };

    (machine, trace)
}

/// Sends `event` to `machine` and returns the result with the trace of the
/// step.
pub(crate) fn send_hall(machine: &mut StateMachine<Hall>, event: hall::Input) -> Step<Hall> {
    let mut trace = Vec::new();
    let result = machine.handle(event, &mut trace);

    (result, trace)
}

/// Sends `event` to `machine` and returns the trace of the step. The step
/// returns a response that is not a failure.
pub(crate) fn run_hall(machine: &mut StateMachine<Hall>, event: hall::Input) -> Trace {
    let (result, trace) = send_hall(machine, event);

    assert!(result.is_ok(), "the step failed: {result:?}");

    trace
}

/// Initializes `washer` and returns it with the trace of the initial
/// transition.
pub(crate) fn init_washer(washer: Washer) -> (StateMachine<Washer>, Trace) {
    let mut trace = Vec::new();
    let machine = match Uninitialized::new(washer).try_init(&mut trace) {
        Ok(machine) => machine,
        Err(failure) => panic!("the initial transition failed with {:?}", failure.error),
    };

    (machine, trace)
}

/// Sends `event` to `machine` and returns the result with the trace of the
/// step.
pub(crate) fn send_washer(
    machine: &mut StateMachine<Washer>,
    event: washer::Input,
) -> Step<Washer> {
    let mut trace = Vec::new();
    let result = machine.handle(event, &mut trace);

    (result, trace)
}

/// Sends `event` to `machine` and returns the trace of the step. The step
/// returns a response that is not a failure.
pub(crate) fn run_washer(machine: &mut StateMachine<Washer>, event: washer::Input) -> Trace {
    let (result, trace) = send_washer(machine, event);

    assert!(result.is_ok(), "the step failed: {result:?}");

    trace
}

/// Initializes `tower` and returns it with the trace of the initial
/// transition.
pub(crate) fn init_tower(tower: Tower) -> (StateMachine<Tower>, Trace) {
    let mut trace = Vec::new();
    let machine = match Uninitialized::new(tower).try_init(&mut trace) {
        Ok(machine) => machine,
        Err(failure) => panic!("the initial transition failed with {:?}", failure.error),
    };

    (machine, trace)
}

/// Sends `event` to `machine` and returns the result with the trace of the
/// step.
pub(crate) fn send_tower(machine: &mut StateMachine<Tower>, event: tower::Input) -> Step<Tower> {
    let mut trace = Vec::new();
    let result = machine.handle(event, &mut trace);

    (result, trace)
}

/// Sends `event` to `machine` and returns the trace of the step. The step
/// returns a response that is not a failure.
pub(crate) fn run_tower(machine: &mut StateMachine<Tower>, event: tower::Input) -> Trace {
    let (result, trace) = send_tower(machine, event);

    assert!(result.is_ok(), "the step failed: {result:?}");

    trace
}

/// Initializes `pier` and returns it with the trace of the initial transition.
pub(crate) fn init_pier(pier: Pier) -> (StateMachine<Pier>, Trace) {
    let mut trace = Vec::new();
    let machine = match Uninitialized::new(pier).try_init(&mut trace) {
        Ok(machine) => machine,
        Err(failure) => panic!("the initial transition failed with {:?}", failure.error),
    };

    (machine, trace)
}

/// Sends `event` to `machine` and returns the result with the trace of the
/// step.
pub(crate) fn send_pier(machine: &mut StateMachine<Pier>, event: pier::Input) -> Step<Pier> {
    let mut trace = Vec::new();
    let result = machine.handle(event, &mut trace);

    (result, trace)
}

/// Sends `event` to `machine` and returns the trace of the step. The step
/// returns a response that is not a failure.
pub(crate) fn run_pier(machine: &mut StateMachine<Pier>, event: pier::Input) -> Trace {
    let (result, trace) = send_pier(machine, event);

    assert!(result.is_ok(), "the step failed: {result:?}");

    trace
}
