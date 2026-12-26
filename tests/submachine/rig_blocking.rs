//! Runs the blocking wrappers of a generated machine as plain functions that
//! return the result and the trace of a step.

use sotu::submachine::blocking::{self, Binding};
use sotu::submachine::{EnterFailure, Entered};
use sotu::{Probe, Submachine};

use super::states::door::Door;
use super::states::washer::{self, Washer};
use crate::Trace;
pub(crate) use crate::steps_blocking::{StateMachine, init, reset, run, send};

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
