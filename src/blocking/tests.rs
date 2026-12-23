use std::vec::Vec;

use crate::Never;
use crate::blocking::{InitFailure, StateMachine, Uninitialized};

mod choice;
mod choice_chains;
mod choice_failures;
mod choice_sources;
mod choice_targets;
mod completion;
mod data;
mod deferral;
mod failures;
mod history;
mod history_active;
mod history_choice;
mod history_data;
mod history_deep;
mod history_entries;
mod history_final;
mod history_nested;
mod history_recording;
mod history_shallow;
mod ill_formed;
mod infallible;
mod initial;
mod lifecycle;
mod local;
mod recovery;
mod reset_submachines;
mod rig;
mod selection;
mod start_drop_order;
mod submachine_defaults;
mod termination;
mod transitions;
mod unsupported;

use rig::{Call, Rig, Scenario, take_records};

/// Initializes a machine that cannot fail and returns it with its trace.
fn init<S: Scenario>() -> (StateMachine<Rig<S, Never>>, Vec<Call>) {
    // The log of the records belongs to the thread, which can have run an
    // earlier test.
    drop(take_records());

    let mut trace = Vec::new();
    let machine = Uninitialized::new(Rig::new()).init(&mut trace);

    (machine, trace)
}

/// Initializes a machine that cannot fail and returns it with an empty trace,
/// so that the trace of a test starts with its first event.
fn started<S: Scenario>() -> (StateMachine<Rig<S, Never>>, Vec<Call>) {
    let (machine, mut trace) = init::<S>();

    trace.clear();

    (machine, trace)
}
