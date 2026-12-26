//! Tests of an awaitable parent machine that runs a child machine in submachine
//! states.
//!
//! The parent and the children are written by hand with the public items of the
//! library. The scenario files of the blocking parent in `tests/submachine` run
//! here for two combinations, with the same steps and the same expected traces:
//!
//! - an awaitable parent and the blocking child of the blocking fixture
//! - an awaitable parent and an awaitable child, whose behaviors suspend
//!
//! Every behavior of the machines writes its name to the context, so each test
//! compares the complete trace of a step. The suspensions do not show in it.

mod awaitable_child;
mod awaitable_levels;
mod blocking_levels;

/// Support that makes behaviors suspend and polls a future by hand.
#[path = "../submachine/pending.rs"]
mod pending;

/// The blocking child of the blocking fixture. The awaitable child shares its
/// types, and a combination of an awaitable parent and a blocking child runs
/// it.
#[path = "../submachine/child.rs"]
mod blocking_child;

/// Includes the files of one combination of a parent and a child in the module
/// that surrounds the macro. `$child` is the module of the child.
macro_rules! combination {
    ($child:ident) => {
        use crate::$child as child;

        #[path = "bindings.rs"]
        mod bindings;
        #[path = "parent.rs"]
        mod parent;
        #[path = "rig.rs"]
        mod rig;

        use rig::{StateMachine, init, reset, run, send};

        #[path = "../submachine/completion.rs"]
        mod completion;
        #[path = "../submachine/completion_failures.rs"]
        mod completion_failures;
        #[path = "../submachine/dispatch.rs"]
        mod dispatch;
        #[path = "enter.rs"]
        mod enter;
        #[path = "../submachine/entry_results.rs"]
        mod entry_results;
        #[path = "../submachine/failures.rs"]
        mod failures;
        #[path = "../submachine/ill_formed.rs"]
        mod ill_formed;
        #[path = "../submachine/lifecycle.rs"]
        mod lifecycle;
        #[path = "../submachine/priority.rs"]
        mod priority;
        #[path = "../submachine/termination.rs"]
        mod termination;
    };
}

// The path makes the files of the combination, which are next to this file, the
// children of the module. Each combination includes the same files on purpose,
// because the scenarios must run with the same expected values in each of them.
#[allow(
    clippy::duplicate_mod,
    reason = "each combination includes the same scenario files"
)]
#[path = "."]
mod with_blocking_child {
    combination!(blocking_child);
}

#[allow(
    clippy::duplicate_mod,
    reason = "each combination includes the same scenario files"
)]
#[path = "."]
mod with_awaitable_child {
    combination!(awaitable_child);

    // Only the behaviors of an awaitable child suspend, so only this combination
    // can drop a step inside a behavior of the child.
    #[path = "dropped.rs"]
    mod dropped;
}

// The nested scenarios run with the lower levels of the blocking fixture and
// with lower levels that suspend.
#[allow(
    clippy::duplicate_mod,
    reason = "each combination includes the same scenario file"
)]
#[path = "."]
mod nested_over_blocking_levels {
    use crate::blocking_levels as levels;

    #[path = "nested.rs"]
    mod nested;
}

#[allow(
    clippy::duplicate_mod,
    reason = "each combination includes the same scenario file"
)]
#[path = "."]
mod nested_over_awaitable_levels {
    use crate::awaitable_levels as levels;

    #[path = "nested.rs"]
    mod nested;
}
