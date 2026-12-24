//! Tests of the awaitable engine.
//!
//! The scenario files in the directory of this module are the scenarios of the
//! blocking engine with the same steps and the same expected values. A scenario
//! calls the wrappers through the functions of `driven`, which poll each
//! future until it completes. The macro `paced` includes all scenario files
//! once for each number of suspensions of a behavior call: one module where
//! behaviors never suspend, and one module where each behavior call suspends
//! once. A scenario has the same expected trace in both modules.
//!
//! The file `suspension` tests the properties that only a suspending engine
//! has, and the file `dropped` tests the steps whose future is dropped.

#[path = "../../tests/engine/awaitable/dropped.rs"]
mod dropped;
#[path = "../../tests/engine/awaitable/pending.rs"]
mod pending;
mod rig;
mod start_drop_order;
#[path = "../../tests/engine/awaitable/suspension.rs"]
mod suspension;

/// Defines a module with the scenario tests, run with behaviors that suspend
/// `$suspensions` times in each call.
macro_rules! paced {
    ($name:ident, $suspensions:expr) => {
        // The path makes the files of the scenarios, which are next to this
        // file, the children of the module. The macro loads each file once for
        // each number of suspensions on purpose, because the scenarios must
        // run with the same expected values in each of them.
        #[allow(clippy::duplicate_mod)]
        #[path = "tests"]
        mod $name {
            use super::rig;

            /// The number of suspensions of each behavior call.
            const SUSPENSIONS: usize = $suspensions;

            #[path = "driven.rs"]
            mod driven;

            use driven::{InitFailure, StateMachine, Uninitialized, init, started};

            #[path = "choice.rs"]
            mod choice;
            #[path = "choice_chains.rs"]
            mod choice_chains;
            #[path = "choice_failures.rs"]
            mod choice_failures;
            #[path = "choice_sources.rs"]
            mod choice_sources;
            #[path = "choice_targets.rs"]
            mod choice_targets;
            #[path = "completion.rs"]
            mod completion;
            #[path = "data.rs"]
            mod data;
            #[path = "deferral.rs"]
            mod deferral;
            #[path = "failures.rs"]
            mod failures;
            #[path = "history.rs"]
            mod history;
            #[path = "history_active.rs"]
            mod history_active;
            #[path = "history_choice.rs"]
            mod history_choice;
            #[path = "history_data.rs"]
            mod history_data;
            #[path = "history_deep.rs"]
            mod history_deep;
            #[path = "history_entries.rs"]
            mod history_entries;
            #[path = "history_final.rs"]
            mod history_final;
            #[path = "history_nested.rs"]
            mod history_nested;
            #[path = "history_recording.rs"]
            mod history_recording;
            #[path = "history_shallow.rs"]
            mod history_shallow;
            #[path = "ill_formed.rs"]
            mod ill_formed;
            #[path = "infallible.rs"]
            mod infallible;
            #[path = "initial.rs"]
            mod initial;
            #[path = "lifecycle.rs"]
            mod lifecycle;
            #[path = "local.rs"]
            mod local;
            #[path = "recovery.rs"]
            mod recovery;
            #[path = "reset_submachines.rs"]
            mod reset_submachines;
            #[path = "selection.rs"]
            mod selection;
            #[path = "submachine_defaults.rs"]
            mod submachine_defaults;
            #[path = "termination.rs"]
            mod termination;
            #[path = "transitions.rs"]
            mod transitions;
            #[path = "unsupported.rs"]
            mod unsupported;
        }
    };
}

paced!(without_suspension, 0);
paced!(with_one_suspension, 1);
