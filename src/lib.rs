//! Composable hierarchical state machines.
//!
//! `sotu` provides hierarchical state machines in which states are grouped
//! under superstates and unhandled events defer to the enclosing node. The
//! crate is `no_std` and never allocates.
//!
//! A machine can mount other machines, including machines defined in other
//! modules or crates, so large systems are assembled from independently
//! written parts.
//!
//! # Correspondence to UML
//!
//! A `sotu` machine is a UML state machine whose transitions are written as
//! handler functions. Each construct of the macros maps to one of UML:
//!
//! | `sotu` construct | UML construct |
//! |------------------|---------------|
//! | `#[state]` and `#[superstate]` handler | All outgoing transitions of that state. The event match is the trigger, the conditions in the handler are the guards, and the returned target and effect are the target and the behavior of the transition. |
//! | [`Super`](Outcome::Super) | No transition of this state is enabled, so the enclosing state is asked. |
//! | [`Handled`](Outcome::Handled) | An internal transition. |
//! | [`Transition(target, e)`](Outcome::Transition) | An external transition with the effect `e`. |
//! | [`LocalTransition(target, e)`](Outcome::LocalTransition) | A local transition with the effect `e`. |
//! | `#[submachine]` handler | The outgoing transitions of the submachine state. |
//! | `#[exit_point_handler]` | The transitions whose source is the exit point. `Handled` and `Super` mean that all their guards are false. |
//! | `#[entry_point_handler]` | The single transition from an entry point into the composite. |
//! | `#[initial]` function or `initial = expr` | The single transition that leaves the initial pseudostate. |
//! | `#[effect_handler]` | The interpreter of every effect behavior of the machine. |
//!
//! Guards are plain code and `sotu` does not check them for side effects. Code
//! in a handler runs before any exit action of the transition it decides on,
//! so side effects of a guard are applied even when the handler then declines
//! the event with `Super`.
//!
//! # Order of a transition
//!
//! A transition of a [`Machine`] that the handler of a node [`Outcome`]
//! describes runs these steps in order:
//!
//! 1. The `before_transition` hook of the machine runs.
//! 2. The exit actions of the states and superstates that the transition
//!    leaves run, innermost first, and the effect of the transition runs after
//!    the last of them. Across exit points of mounted machines each effect
//!    except the outermost runs before the exit action of its mount node,
//!    innermost machine first, and a crossing that the parent declines runs
//!    nothing.
//! 3. The machine swaps its current state for the target.
//! 4. The entry actions of the states and superstates that the transition
//!    enters run, outermost first. The initial effect of a composite runs right
//!    after its entry action when the composite lies at or below the node that
//!    the target names, and the entry effect of an entry point runs right after
//!    the entry action of its mount.
//! 5. The `after_transition` hook of the machine runs.
//!
//! A transition to [`Target::Terminate`] runs its effect, runs no exit action
//! for the levels that stay active, and fires neither hook. When an exit point
//! handler of a mounted machine answers with it, the crossed levels exit first
//! and their effects run as in step 2. A transition to [`Target::ExitPoint`]
//! fires neither hook either. The machine's own initial effect runs before
//! the first entry action when the machine is initialized or restarted, but not
//! when a deserialized machine is initialized. The `sotu-macros` crate
//! documents the keys that configure each step, starting with `#[state_machine]`.
//!
#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

#[cfg(feature = "async")]
pub mod awaitable;
pub mod blocking;
mod decision;
pub mod event;
mod hierarchy;
mod hook;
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
    Event, action, completion, effect_handler, entry_point_handler, exit_point_handler,
    final_state, initial, state, state_machine, submachine, superstate,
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
        Event, action, completion, effect_handler, entry_point_handler, exit_point_handler,
        final_state, initial, state, state_machine, submachine, superstate,
    };
}
