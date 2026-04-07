//! The engine for machines whose behavior does not suspend.
//!
//! A machine runs in this module if it implements [`Behavior`]. The engine
//! calls the behavior of the machine, one call after the other, and returns
//! when the step is complete. Use this module for a machine that has no
//! `async` function.
//!
//! The life of a machine has two stages. An [`Uninitialized`] value holds the
//! data of the machine and has no configuration. Its `init` method runs the
//! initial transition of the machine and returns a [`StateMachine`], which
//! holds the data and the active leaf state.
//!
//! The engine calls the functions of a machine in the order in which UML runs
//! them. [`StateMachine::handle`] offers an event to the handlers of the
//! states, starting with the active leaf state and continuing outward. The
//! first answer other than [`Outcome::Unhandled`](crate::Outcome::Unhandled)
//! decides. Only after that the engine runs a transition: it exits the active
//! states below the boundary of the transition, innermost first, runs the
//! effect, and then enters the composite states from the outermost one
//! inwards. Each entry behavior runs when its state is entered.
//!
//! # Local transitions
//!
//! A composite state can answer [`Outcome::LocalTransition`](crate::Outcome::LocalTransition)
//! with a target that it properly contains. The transition then exits only the
//! active states below the composite state and enters the states down to the
//! target. The engine does not run the exit behavior or the entry behavior of
//! the composite state.
//!
//! A local transition is ill-formed if a simple state answers it, or if the
//! target is the composite state itself, a state that contains the composite
//! state, or a state outside it. A debug build asserts this. A release build
//! takes the transition as an external transition.
//!
//! # Targets that the engine cannot enter
//!
//! The engine enters a target that names a simple state, a final state or a
//! composite state. A target that names a history, a choice, a submachine
//! state, an exit point or the terminate pseudostate is a logic error. A debug
//! build asserts this. A release build runs the exit behaviors and the effect
//! of the transition, and then ends the transition at once. An initial
//! transition has no exit behaviors. The machine has then no configuration,
//! and [`StateMachine::is_poisoned`] returns `true`. The one exception is a
//! history target: a release build enters the composite state by default, as
//! it does for a composite state without history.

mod behavior;
mod driver;
mod wrapper;

pub use behavior::Behavior;
pub use wrapper::{InitFailure, StateMachine, Uninitialized};

#[cfg(test)]
mod tests;
