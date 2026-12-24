//! The scenarios with the blocking driver.

use sotu::blocking::{InitFailure, StateMachine, Uninitialized};

use start::{init, started};

mod rig;

#[path = "start.rs"]
mod start;

#[path = "scenarios/choice.rs"]
mod choice;
#[path = "scenarios/choice_chains.rs"]
mod choice_chains;
#[path = "scenarios/choice_failures.rs"]
mod choice_failures;
#[path = "scenarios/choice_sources.rs"]
mod choice_sources;
#[path = "scenarios/choice_targets.rs"]
mod choice_targets;
#[path = "scenarios/completion.rs"]
mod completion;
#[path = "scenarios/data.rs"]
mod data;
#[path = "scenarios/deferral.rs"]
mod deferral;
#[path = "scenarios/failures.rs"]
mod failures;
#[path = "scenarios/history.rs"]
mod history;
#[path = "scenarios/history_active.rs"]
mod history_active;
#[path = "scenarios/history_choice.rs"]
mod history_choice;
#[path = "scenarios/history_data.rs"]
mod history_data;
#[path = "scenarios/history_deep.rs"]
mod history_deep;
#[path = "scenarios/history_entries.rs"]
mod history_entries;
#[path = "scenarios/history_final.rs"]
mod history_final;
#[path = "scenarios/history_nested.rs"]
mod history_nested;
#[path = "scenarios/history_recording.rs"]
mod history_recording;
#[path = "scenarios/history_shallow.rs"]
mod history_shallow;
#[path = "scenarios/ill_formed.rs"]
mod ill_formed;
#[path = "scenarios/infallible.rs"]
mod infallible;
#[path = "scenarios/initial.rs"]
mod initial;
#[path = "scenarios/lifecycle.rs"]
mod lifecycle;
#[path = "scenarios/local.rs"]
mod local;
#[path = "scenarios/recovery.rs"]
mod recovery;
#[path = "scenarios/reset_submachines.rs"]
mod reset_submachines;
#[path = "scenarios/selection.rs"]
mod selection;
#[path = "scenarios/start_drop_order.rs"]
mod start_drop_order;
#[path = "scenarios/submachine_defaults.rs"]
mod submachine_defaults;
#[path = "scenarios/termination.rs"]
mod termination;
#[path = "scenarios/transitions.rs"]
mod transitions;
#[path = "scenarios/unsupported.rs"]
mod unsupported;
