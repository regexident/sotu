//! Hierarchical state machines with the semantics of UML state machines.
//!
//! The crate is `no_std`, does not allocate and contains no `unsafe` code.
//!
//! A machine is a type that implements [`Machine`]. Its associated types name
//! the states, the events, the effects and the other parts of the machine. A
//! feature that a machine does not use has the type [`Never`] or `()`, so that
//! the feature costs the machine no code and no data.
//!
//! A function that handles an event answers with an [`Outcome`]. A transition
//! ends in a [`Target`], which names a vertex of the machine and can carry an
//! effect. The types of this crate carry no lifetime and do not depend on the
//! way that a machine runs.
//!
//! A hand-written machine implements [`Machine`] and the traits
//! [`StateNode`], [`CompositeNode`] and [`HistoryStore`] for its types. Import
//! [`prelude`] for the items that most code needs.
//!
//! The module [`blocking`] runs a machine that has no `async` function. The
//! module [`awaitable`] runs a machine that has at least one `async` function.
//! The module [`submachine`] has what a parent machine needs to run a child
//! machine in one of its states.
//!
//! # Failures
//!
//! UML specifies no failure semantics. Its rules describe a run in which no
//! behavior fails and no step stops before its end. In this crate, a function
//! of a machine can fail, and the machine can recover from the failure. An
//! awaitable step can also be dropped before it finishes. The rules for these
//! cases are an extension of UML. The extension does not change a run in which
//! every function succeeds and every step finishes. The module [`blocking`]
//! describes what a machine does after a failure, and the module [`awaitable`]
//! describes a step that does not finish.
//!
//! # Submachine states
//!
//! A submachine state runs a child machine. The parent owns the child in a
//! field of the type [`Submachine`]. The field holds the data, the
//! configuration and the history of the child. The variant of the submachine
//! state in the type `State` of the parent is a unit variant. To read the
//! state of the child, call [`Submachine::state`] on the field.
//!
//! When the parent exits the submachine state, or when a transition of the
//! child goes to an exit point, the field keeps the leaf of the child, with its
//! data, as a record. A deep history of the parent that restores the submachine
//! state enters the child at this leaf. Each other entry of the state and the
//! end of the run drop the record. The record is lost if the entry behavior of
//! the submachine state fails, also when a deep history restores the state. It
//! is also lost if a behavior of the child fails during the restore, or if the
//! parent later abandons the restored child without an exit.
//!
//! A child that has exit points needs a continuation. The continuation is a
//! function without receiver that maps an exit point of the child to a target
//! of the parent. It cannot fail and it reads no state. To decide at run time,
//! map the exit point to a choice. If the continuation maps an exit point to
//! the terminate pseudostate, the child and the submachine state exit, and the
//! machine ends without further exit behaviors. The child can also reach an
//! exit point while the parent enters it, and the continuation applies in the
//! same way. It also applies if the recovery of the child ends at an exit
//! point. The parent then continues and does not recover, and the caller still
//! receives the error of the child. If a behavior of the continuation fails,
//! the parent recovers, and the caller receives this later error.
//!
//! If a machine drops its configuration without exit behaviors, it discards the
//! active child with [`Machine::discard_submachine`]. The end of a run clears
//! each submachine field with [`Machine::reset_submachines`].
//! [`Submachine::discard`] drops the configuration or the record of the child
//! and keeps its history. [`Submachine::reset`] drops the configuration, the
//! record and the history. The module [`submachine`] has an example.

// sotu[impl platform.no-std]
#![no_std]
#![forbid(unsafe_code)]
#![deny(missing_docs)]

#[cfg(test)]
extern crate std;

pub mod awaitable;
pub mod blocking;
mod carries;
mod child;
mod event_map;
mod failure;
mod machine;
mod never;
mod outcome;
mod planner;
pub mod prelude;
mod response;
pub mod submachine;
mod target;

pub use carries::Carries;
pub use child::Submachine;
pub use event_map::{EventMap, Probe, SubEvent};
pub use failure::{Failed, Failure};
pub use machine::{CompositeNode, HistoryKind, HistoryStore, Machine, StateKind, StateNode};
pub use never::Never;
pub use outcome::Outcome;
pub use response::{Rejection, Response, Termination};
pub use target::Target;

#[cfg(feature = "macros")]
pub use sotu_macros::{
    Event, choice, composite_state, effect, entry_point, final_state, state, state_machine,
    submachine_state,
};

/// The items that the code of the macros refers to.
///
/// This module is not part of the public interface. Its content can change in
/// every release. The macros reach the items of this crate only through this
/// module, so that the generated code has one place to depend on.
#[doc(hidden)]
pub mod __private {
    pub use crate::{
        Carries, CompositeNode, HistoryKind, HistoryStore, Machine, Never, Outcome, Probe,
        StateKind, StateNode, SubEvent, Submachine, Target,
    };

    /// The items of the submachine states.
    pub mod submachine {
        pub use crate::submachine::{DispatchFailure, Dispatched, EnterFailure, Entered, Entrance};

        /// Marks the exit point type of a child that has no exit point.
        ///
        /// The code of a submachine state without the key `exit_point` needs
        /// the mark, so that the compiler rejects a child that can leave
        /// through an exit point and has no continuation.
        #[diagnostic::on_unimplemented(
            message = "The child of this submachine state has exit points, but the state has no key `exit_point`.",
            label = "This child has exit points.",
            note = "Add the key `exit_point = function` to `#[submachine_state]`. The function takes the exit point and returns the target of the parent."
        )]
        pub trait WithoutExitPoints {}

        impl WithoutExitPoints for crate::Never {}

        /// The operations of the blocking engine.
        pub mod blocking {
            pub use crate::submachine::blocking::{
                Binding, completed, dispatch, enter, exit, restore,
            };
        }

        /// The operations of the awaitable engine.
        pub mod awaitable {
            pub use crate::submachine::awaitable::{
                Binding, completed, dispatch, enter, exit, restore,
            };
        }
    }

    /// The items of the awaitable engine.
    pub mod awaitable {
        pub use crate::awaitable::{Behavior, Uninitialized};
    }

    /// The items of the blocking engine.
    pub mod blocking {
        pub use crate::blocking::{Behavior, Uninitialized};
    }
}

#[cfg(test)]
mod tests;
