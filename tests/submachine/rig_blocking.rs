//! Runs the blocking wrappers of a generated machine as plain functions that
//! return the result and the trace of a step.

use core::fmt::Debug;

pub(crate) use sotu::blocking::StateMachine;
use sotu::blocking::{Behavior, Uninitialized};
use sotu::submachine::blocking::{self, Binding};
use sotu::submachine::{EnterFailure, Entered};
use sotu::{Failure, Probe, Response, Submachine};

use super::states::door::Door;
use super::states::washer::{self, Washer};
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

/// A binding for the submachine state `Loading` that a test passes to the
/// operation `enter`.
struct Loading;

impl Binding<Washer> for Loading {
    type Child = Door;
    type Events = Probe;

    fn submachine(parent: &Washer) -> &Submachine<Door> {
        &parent.door
    }

    fn submachine_mut(parent: &mut Washer) -> &mut Submachine<Door> {
        &mut parent.door
    }

    fn context<'a, 'ctx, 'data: 'ctx>(context: &'a mut Trace) -> &'a mut Trace {
        context
    }
}

/// Runs the operation `enter` of the submachine state `Loading` with `state`.
pub(crate) fn enter_loading(
    washer: &mut Washer,
    state: washer::State,
) -> Result<Entered<Washer>, EnterFailure<Washer>> {
    blocking::enter::<Loading, _>(washer, state, None, &mut Vec::new())
}
