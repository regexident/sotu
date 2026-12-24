//! The scenarios with the awaitable driver, and the tests of what only this
//! driver has.
//!
//! The macro `paced` includes all scenario files once for each number of
//! suspensions of a behavior call. A scenario calls the wrappers through the
//! functions of `driven`, which poll each future until it completes.
//!
//! The file `suspension` tests the properties that only a suspending engine
//! has, and the file `dropped` tests the steps whose future is dropped. Both
//! poll the futures of the wrappers by hand.

use std::vec::Vec;

use sotu::Never;
use sotu::awaitable::{StateMachine, Uninitialized};

use pending::block_on;

use crate::machine::{Answer, Call, Destination, Effect, Node, Rig, State, ToDeep};

mod dropped;
mod pending;
mod rig;
mod suspension;

/// Defines a module with the scenario tests, run with behaviors that suspend
/// `$suspensions` times in each call.
macro_rules! paced {
    ($name:ident, $suspensions:expr) => {
        #[allow(
            clippy::duplicate_mod,
            reason = "each number of suspensions runs the same scenario files"
        )]
        #[path = "scenarios"]
        mod $name {
            /// The number of suspensions of each behavior call.
            const SUSPENSIONS: usize = $suspensions;

            #[path = "../awaitable/driven.rs"]
            mod driven;
            #[path = "../start.rs"]
            mod start;

            use driven::{InitFailure, StateMachine, Uninitialized};
            use start::{init, started};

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
            #[path = "start_drop_order.rs"]
            mod start_drop_order;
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

/// The event that moves the active leaf `Deep` to `Beside` with an effect.
fn deep_to_beside() -> [(Node, Answer); 1] {
    [(
        Node::State(State::Deep),
        Answer::Transition(Destination::State(State::Beside), Some(Effect::Taken)),
    )]
}

/// Initializes a machine that never suspends and returns it in `Deep` with an
/// empty trace.
fn started_in_deep() -> (StateMachine<Rig<ToDeep, Never>>, Vec<Call>) {
    let mut trace = Vec::new();
    let machine = block_on(0, Uninitialized::new(Rig::new()).init(&mut trace));

    trace.clear();

    (machine, trace)
}
