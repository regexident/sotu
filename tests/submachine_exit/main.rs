//! Tests of a parent that leaves the child of a submachine state through an exit
//! point of the child.
//!
//! The machines are written by hand with the public items of the library. Every
//! behavior of the machines writes its name to the context, so each test
//! compares the complete trace of a step.

mod leaver;
mod outer;
mod top;

/// The trace of a step. It is also the context of the machines.
type Log = Vec<&'static str>;

/// Includes the files of one root machine in the module that surrounds them.
/// The path makes the files, which are next to this file, the children of the
/// module. The module `root` names the root machine of the scenarios.
#[allow(
    clippy::duplicate_mod,
    reason = "each root includes the same helper file"
)]
#[path = "."]
mod single {
    mod root {
        pub use crate::top::Top as Root;
    }

    use crate::top;

    #[path = "rig.rs"]
    mod rig;

    #[path = "choice.rs"]
    mod choice;
    #[path = "completion.rs"]
    mod completion;
    #[path = "single.rs"]
    mod scenarios;
}

#[allow(
    clippy::duplicate_mod,
    reason = "each root includes the same helper file"
)]
#[path = "."]
mod nested {
    mod root {
        pub use crate::outer::Outer as Root;
    }

    use crate::{outer, top};

    #[path = "rig.rs"]
    mod rig;

    #[path = "nested_completion.rs"]
    mod completion;
    #[path = "nested.rs"]
    mod scenarios;
}
