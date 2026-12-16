//! Scenarios that run the reference model on the machines of the scenario tests
//! of the library.
//!
//! Each scenario builds the description of a machine that another test of the
//! repository drives through the engine. Its expected trace is copied as a
//! literal from that test, so the model and the engine meet the same hand
//! derived expectation and neither one produces it.

#[path = "../model/mod.rs"]
#[allow(
    dead_code,
    unused_imports,
    reason = "each test crate uses a part of the model"
)]
mod model;

mod dock;
mod rig;

mod choice_chains;
mod choice_failures;
mod choice_sources;
mod choice_targets;
mod choices;
mod completion;
mod data;
mod deferral;
mod failures;
mod flat;
mod hierarchy;
mod history;
mod history_choices;
mod history_data;
mod history_entries;
mod history_kinds;
mod history_paths;
mod lifecycle;
mod recovery;
mod selection;
mod submachine_completion;
mod submachine_entry;
mod submachine_entry_results;
mod submachine_events;
mod submachine_failures;
mod submachine_instances;
mod submachine_lifecycle;
mod submachine_nested;
mod submachine_priority;
mod submachine_resume;
mod submachine_validation;
mod termination;
mod transitions;
mod validation;
