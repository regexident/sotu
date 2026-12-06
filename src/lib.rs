//! Composable hierarchical state machines.
//!
//! `sotu` provides hierarchical state machines in which states are grouped
//! under superstates and unhandled events defer to the enclosing node. The
//! crate is `no_std` and never allocates.
//!
//! A machine can mount other machines, including machines defined in other
//! modules or crates, so large systems are assembled from independently
//! written parts.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

#[cfg(feature = "async")]
pub mod awaitable;
pub mod blocking;
mod decision;
pub mod event;
mod hierarchy;
mod machine;
mod node;
mod outcome;
#[doc(hidden)]
pub mod private;
#[cfg(feature = "serde")]
mod serde_support;
mod termination;

pub use decision::Decision;
pub use machine::Machine;
pub use node::{StateOrSuperstate, SubmachineNode};
pub use outcome::{Outcome, StateTarget, Target};
#[cfg(feature = "macros")]
pub use sotu_macros::{
    Event, action, effect_handler, entry_point_handler, exit_point_handler, initial, state,
    state_machine, submachine, superstate,
};
pub use termination::Termination;

// Compiles and runs the Rust samples of "README.md" as doc tests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;

/// Common imports for writing state machines.
pub mod prelude {
    #[cfg(feature = "async")]
    pub use crate::awaitable::{IntoStateMachineExt as _, StateExt as _, SuperstateExt as _};
    pub use crate::blocking::{
        InitializedStateMachine, IntoStateMachine, State, StateMachine, Superstate,
        UninitializedStateMachine,
    };
    pub use crate::blocking::{IntoStateMachineExt as _, StateExt as _, SuperstateExt as _};
    pub use crate::machine::Machine;
    pub use crate::node::{StateOrSuperstate, SubmachineNode};
    pub use crate::outcome::Outcome::{self, *};
    pub use crate::outcome::{StateTarget, Target};
    pub use crate::termination::Termination;

    #[cfg(feature = "macros")]
    pub use sotu_macros::{
        Event, action, effect_handler, entry_point_handler, exit_point_handler, initial, state,
        state_machine, submachine, superstate,
    };
}
