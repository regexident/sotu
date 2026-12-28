//! The helpers that start the machine of a scenario. The module of each driver
//! includes this file, and the helpers call the wrappers that the module gives.

use std::vec::Vec;

use sotu::Never;

use super::{StateMachine, Uninitialized};
use crate::machine::{Call, Fault, Rig, Scenario, take_records};

/// Initializes a machine that cannot fail and returns it with its trace.
pub(super) fn init<S: Scenario>() -> (StateMachine<Rig<S, Never>>, Vec<Call>) {
    // The log of the records belongs to the thread, which can have run an
    // earlier test.
    drop(take_records());

    let mut trace = Vec::new();
    let machine = Uninitialized::new(Rig::new()).init(&mut trace);

    (machine, trace)
}

/// Initializes a machine that cannot fail and returns it with an empty trace,
/// so that the trace of a test starts with its first event.
pub(super) fn started<S: Scenario>() -> (StateMachine<Rig<S, Never>>, Vec<Call>) {
    let (machine, mut trace) = init::<S>();

    trace.clear();

    (machine, trace)
}

/// Initializes a machine that fails on `call` and returns it with an empty
/// trace. The call must not occur during the initial transition.
pub(super) fn started_failing<S: Scenario>(call: Call) -> (StateMachine<Rig<S, Fault>>, Vec<Call>) {
    let mut trace = Vec::new();
    let machine = Uninitialized::new(Rig::failing_on(call)).try_init(&mut trace);
    let Ok(machine) = machine else {
        panic!("the initial transition does not call {call:?}");
    };

    trace.clear();

    (machine, trace)
}
