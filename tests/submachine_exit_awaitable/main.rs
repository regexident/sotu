//! Tests of an awaitable parent that leaves the child of a submachine state
//! through an exit point of the child.
//!
//! The scenario files of the blocking fixture in `tests/submachine_exit` run
//! here for these combinations, with the same steps and the same expected
//! traces:
//!
//! - an awaitable parent and the blocking child of the blocking fixture
//! - an awaitable parent and an awaitable child, whose behaviors suspend
//! - an awaitable root machine, a blocking middle machine and a blocking child
//! - an awaitable root machine, an awaitable middle machine and an awaitable
//!   child
//!
//! Every behavior of the machines writes its name to the context, so each test
//! compares the complete trace of a step. The suspensions do not show in it.

mod awaitable_leaver;

/// Support that makes behaviors suspend and polls a future by hand.
#[path = "../submachine_awaitable/pending.rs"]
mod pending;

/// The blocking child of the blocking fixture. The awaitable child shares its
/// types, and the blocking middle machine runs it.
#[path = "../submachine_exit/leaver.rs"]
mod leaver;

/// The blocking middle machine of the blocking fixture. The awaitable middle
/// machine shares its types, and a combination with a blocking middle machine
/// runs it.
#[path = "../submachine_exit/top.rs"]
mod top;

/// The blocking root machine of the blocking fixture. The awaitable root
/// machine shares its types.
#[allow(
    dead_code,
    reason = "the awaitable root machine uses the types of the module only"
)]
#[path = "../submachine_exit/outer.rs"]
mod outer;

/// The trace of a step. It is also the context of the machines.
type Log = Vec<&'static str>;

#[allow(
    clippy::duplicate_mod,
    reason = "each combination includes the same scenario files"
)]
#[path = "."]
mod single_with_blocking_child {
    use crate::leaver;

    mod root {
        pub use super::top::Top as Root;
    }

    #[path = "rig.rs"]
    mod rig;
    #[path = "top.rs"]
    mod top;

    #[path = "../submachine_exit/choice.rs"]
    mod choice;
    #[path = "../submachine_exit/completion.rs"]
    mod completion;
    #[path = "../submachine_exit/single.rs"]
    mod scenarios;
}

#[allow(
    clippy::duplicate_mod,
    reason = "each combination includes the same scenario files"
)]
#[path = "."]
mod single_with_awaitable_child {
    use crate::awaitable_leaver as leaver;

    mod root {
        pub use super::top::Top as Root;
    }

    #[path = "rig.rs"]
    mod rig;
    #[path = "top.rs"]
    mod top;

    #[path = "../submachine_exit/choice.rs"]
    mod choice;
    #[path = "../submachine_exit/completion.rs"]
    mod completion;
    #[path = "../submachine_exit/single.rs"]
    mod scenarios;
}

#[allow(
    clippy::duplicate_mod,
    reason = "each combination includes the same scenario files"
)]
#[path = "."]
mod nested_with_blocking_child {
    use crate::top;

    mod root {
        pub use super::outer::Outer as Root;
    }

    #[path = "outer.rs"]
    mod outer;
    #[path = "rig.rs"]
    mod rig;

    #[path = "../submachine_exit/nested_completion.rs"]
    mod completion;
    #[path = "../submachine_exit/nested.rs"]
    mod scenarios;
}

#[allow(
    clippy::duplicate_mod,
    reason = "each combination includes the same scenario files"
)]
#[path = "."]
mod nested_with_awaitable_child {
    use crate::awaitable_leaver as leaver;

    mod root {
        pub use super::outer::Outer as Root;
    }

    #[path = "outer.rs"]
    mod outer;
    #[path = "rig.rs"]
    mod rig;
    #[path = "top.rs"]
    mod top;

    #[path = "../submachine_exit/nested_completion.rs"]
    mod completion;
    #[path = "../submachine_exit/nested.rs"]
    mod scenarios;
}
