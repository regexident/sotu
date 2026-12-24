use std::vec::Vec;

use crate::Never;
use crate::blocking::{InitFailure, StateMachine, Uninitialized};

#[path = "../../tests/engine/scenarios/choice.rs"]
mod choice;
#[path = "../../tests/engine/scenarios/choice_chains.rs"]
mod choice_chains;
#[path = "../../tests/engine/scenarios/choice_failures.rs"]
mod choice_failures;
#[path = "../../tests/engine/scenarios/choice_sources.rs"]
mod choice_sources;
#[path = "../../tests/engine/scenarios/choice_targets.rs"]
mod choice_targets;
#[path = "../../tests/engine/scenarios/completion.rs"]
mod completion;
#[path = "../../tests/engine/scenarios/data.rs"]
mod data;
#[path = "../../tests/engine/scenarios/deferral.rs"]
mod deferral;
#[path = "../../tests/engine/scenarios/failures.rs"]
mod failures;
#[path = "../../tests/engine/scenarios/history.rs"]
mod history;
#[path = "../../tests/engine/scenarios/history_active.rs"]
mod history_active;
#[path = "../../tests/engine/scenarios/history_choice.rs"]
mod history_choice;
#[path = "../../tests/engine/scenarios/history_data.rs"]
mod history_data;
#[path = "../../tests/engine/scenarios/history_deep.rs"]
mod history_deep;
#[path = "../../tests/engine/scenarios/history_entries.rs"]
mod history_entries;
#[path = "../../tests/engine/scenarios/history_final.rs"]
mod history_final;
#[path = "../../tests/engine/scenarios/history_nested.rs"]
mod history_nested;
#[path = "../../tests/engine/scenarios/history_recording.rs"]
mod history_recording;
#[path = "../../tests/engine/scenarios/history_shallow.rs"]
mod history_shallow;
#[path = "../../tests/engine/scenarios/ill_formed.rs"]
mod ill_formed;
#[path = "../../tests/engine/scenarios/infallible.rs"]
mod infallible;
#[path = "../../tests/engine/scenarios/initial.rs"]
mod initial;
#[path = "../../tests/engine/scenarios/lifecycle.rs"]
mod lifecycle;
#[path = "../../tests/engine/scenarios/local.rs"]
mod local;
#[path = "../../tests/engine/scenarios/recovery.rs"]
mod recovery;
#[path = "../../tests/engine/scenarios/reset_submachines.rs"]
mod reset_submachines;
#[path = "../../tests/engine/machine.rs"]
mod rig;
#[path = "../../tests/engine/scenarios/selection.rs"]
mod selection;
mod start_drop_order;
#[path = "../../tests/engine/scenarios/submachine_defaults.rs"]
mod submachine_defaults;
#[path = "../../tests/engine/scenarios/termination.rs"]
mod termination;
#[path = "../../tests/engine/scenarios/transitions.rs"]
mod transitions;
#[path = "../../tests/engine/scenarios/unsupported.rs"]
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
