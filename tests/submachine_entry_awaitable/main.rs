//! Tests of an awaitable parent that enters the child of a submachine state
//! through an entry point of the child.
//!
//! The scenario files of the blocking parent in `tests/submachine_entry` run
//! here for two combinations, with the same steps and the same expected traces:
//!
//! - an awaitable parent and the blocking child of the blocking fixture
//! - an awaitable parent and an awaitable child, whose behaviors suspend
//!
//! Every behavior of the machines writes its name to the context, so each test
//! compares the complete trace of a step. The suspensions do not show in it.

mod awaitable_inner;
mod awaitable_middle;

/// Support that makes behaviors suspend and polls a future by hand.
#[path = "../submachine_awaitable/pending.rs"]
mod pending;

/// The blocking grandchild of the blocking fixture. The awaitable grandchild
/// shares its types, and the blocking child runs it.
#[path = "../submachine_entry/inner.rs"]
mod inner;

/// The blocking child of the blocking fixture. The awaitable child shares its
/// types, and a combination of an awaitable parent and a blocking child runs
/// it.
#[path = "../submachine_entry/middle.rs"]
mod blocking_middle;

/// The trace of a step. It is also the context of the machines.
type Log = Vec<&'static str>;

/// Includes the files of one combination of a parent and a child in the module
/// that surrounds the macro. `$middle` is the module of the child.
macro_rules! combination {
    ($middle:ident) => {
        use crate::$middle as middle;

        #[path = "rig.rs"]
        mod rig;
        #[path = "top.rs"]
        mod top;

        use rig::{init, run, send};

        #[path = "../submachine_entry/results.rs"]
        mod results;
        #[path = "../submachine_entry/trace.rs"]
        mod trace;
    };
}

// The path makes the files of the combination, which are next to this file, the
// children of the module. Each combination includes the same scenario files on
// purpose, because the scenarios must run with the same expected values in each
// of them.
#[allow(
    clippy::duplicate_mod,
    reason = "each combination includes the same scenario files"
)]
#[path = "."]
mod with_blocking_child {
    combination!(blocking_middle);
}

#[allow(
    clippy::duplicate_mod,
    reason = "each combination includes the same scenario files"
)]
#[path = "."]
mod with_awaitable_child {
    combination!(awaitable_middle);
}
