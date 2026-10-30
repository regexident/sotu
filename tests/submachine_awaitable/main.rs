//! Tests of an awaitable parent machine that runs a child machine in submachine
//! states.
//!
//! The parent is written by hand with the public items of the library. The
//! scenario files of the blocking parent in `tests/submachine` run here, with
//! the same steps and the same expected traces, for an awaitable parent and the
//! blocking child of the blocking fixture.
//!
//! Every behavior of the machines writes its name to the context, so each test
//! compares the complete trace of a step. The suspensions do not show in it.

mod pending;

/// The blocking child of the blocking fixture.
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

        use rig::{StateMachine, init, run, send};

        #[path = "../submachine/completion.rs"]
        mod completion;
        #[path = "../submachine/completion_failures.rs"]
        mod completion_failures;
        #[path = "../submachine/dispatch.rs"]
        mod dispatch;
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
