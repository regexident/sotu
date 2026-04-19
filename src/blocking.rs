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
//! # Completion events
//!
//! After a transition makes a state the active leaf, the engine raises the
//! completion event of that state before the call returns. No other event runs
//! before it.
//!
//! A simple state gets its completion event right after its entry behavior.
//! The engine calls [`Behavior::state_completion`]. If it returns a
//! transition, the engine runs it with the simple state as its source.
//!
//! A final state in the region of a composite state completes the composite
//! state. The engine calls [`Behavior::composite_completion`]. If it returns a
//! transition, the engine runs it with the composite state as its source. A
//! final state has no exit behavior, so the transition runs the exit behavior
//! of the composite state right after the entry of the final state.
//!
//! The engine repeats this for the leaf that a completion transition enters,
//! so a chain of completion transitions is one step. A completion function
//! that returns [`Outcome::Unhandled`](crate::Outcome::Unhandled) has a false
//! guard. The configuration is then stable, and the engine does not raise the
//! completion event again while the state stays active. A completion event
//! has no trigger, so the answers `Handled`, `Defer` and `LocalTransition` are
//! logic errors. A debug build asserts this. A release build takes each of
//! them as `Unhandled`.
//!
//! # Termination
//!
//! A root machine ends if the top region reaches a final state. The engine
//! then calls no function. In particular, it runs no exit behavior for the
//! final state or for any other state. [`StateMachine::handle`] returns
//! [`Response::Terminated`](crate::Response::Terminated), and
//! [`StateMachine::termination`] returns
//! [`Termination::Completed`](crate::Termination::Completed). A machine whose
//! initial transition ends at such a final state is terminated when
//! [`Uninitialized::init`] returns.
//!
//! A transition to an exit point ends a root machine in another way. The
//! engine exits every active state, innermost first, and then runs the effect
//! of the transition. [`StateMachine::termination`] returns
//! [`Termination::Exited`](crate::Termination::Exited) with the exit point,
//! and [`StateMachine::handle`] returns
//! [`Response::Terminated`](crate::Response::Terminated). The same holds if
//! the initial transition or a completion transition goes to an exit point.
//!
//! A transition to the terminate pseudostate ends a root machine at once. The
//! engine runs the effect of the transition and no exit behavior.
//! [`StateMachine::termination`] returns
//! [`Termination::Terminated`](crate::Termination::Terminated), and
//! [`StateMachine::handle`] returns
//! [`Response::Terminated`](crate::Response::Terminated).
//!
//! A terminated machine has no configuration, so [`StateMachine::state`]
//! returns `None`. It is not poisoned. It returns each event in
//! [`Failure::Rejected`] with
//! [`Rejection::Terminated`](crate::Rejection::Terminated) and calls no
//! function.
//!
//! # Resume
//!
//! [`Uninitialized::resume`] starts a machine at a given leaf state and runs no
//! behavior. The composite states that contain the leaf are active, so a
//! handler of such a composite state answers an event that the leaf leaves
//! unhandled, and a transition out of such a composite state runs its exit
//! behavior. Use this function to start a machine at a configuration that the
//! initial transition does not reach.
//!
//! # Reset
//!
//! [`StateMachine::try_reset`] puts a machine back to work in each status:
//! active, terminated and poisoned. The engine drops the configuration without
//! a call of an exit behavior, and then runs the initial transition as
//! [`Uninitialized::try_init`] does. The data of the machine keeps the changes
//! that the earlier behaviors made.
//!
//! # Failures
//!
//! Each function of [`Behavior`] returns a `Result` with the error type
//! [`Machine::Error`](crate::Machine::Error). The kind of the failure depends
//! on the function that returns the error.
//!
//! - A handler fails during selection. The engine calls no further function.
//!   [`StateMachine::handle`] returns [`Failure::Selection`] with the error
//!   and the event. The configuration does not change, and the machine stays
//!   active.
//! - A completion function fails. The engine consumed the completion event.
//!   [`StateMachine::handle`] returns [`Failure::Completion`] with the error.
//!   The machine stays active in the state that it entered last.
//! - An exit behavior, the effect function or an entry behavior fails during
//!   a transition, also in a transition that a completion function selected.
//!   The engine calls no further function, except [`Behavior::recovery`]
//!   and the functions that run after it. [`StateMachine::handle`] returns
//!   [`Failure::Execution`]. If the machine has no recovery function, the
//!   field `recovered` is `false` and the machine is poisoned.
//!
//! A poisoned machine has no configuration. Its [`StateMachine::state`]
//! returns `None`, and its [`StateMachine::is_poisoned`] returns `true`. It
//! returns each event in [`Failure::Rejected`] with
//! [`Rejection::Poisoned`](crate::Rejection::Poisoned) and calls no function.
//! To put a poisoned machine back to work, call [`StateMachine::try_reset`].
//! To leave it, drop it, or call [`StateMachine::into_inner`] to get the data
//! of the machine.
//!
//! A failure during the initial transition has the same effect. The method
//! [`Uninitialized::try_init`] returns an [`InitFailure`] with the error and
//! the machine. The machine is poisoned, unless [`Behavior::recovery`] names a
//! target that the engine entered. In this case the machine is active and
//! `recovered` is `true`. If a completion function fails, the machine in the
//! [`InitFailure`] is also active and `recovered` is `true`. The method
//! [`StateMachine::try_reset`] reports the same cases in a [`Failed`].
//!
//! A machine with the error type [`Never`](crate::Never) cannot fail. It has
//! no value of the failure variants other than [`Failure::Rejected`], and
//! [`Uninitialized::init`] and [`StateMachine::reset`] return without a
//! `Result`. The methods `init` and `reset` do not exist for a machine with
//! another error type.
//!
//! # Recovery
//!
//! A machine can name a place to go after a failure during a transition. The
//! default function [`Behavior::recovery`] returns `None`. A machine that
//! overrides it returns a target.
//!
//! If an exit behavior, the effect function or an entry behavior fails, the
//! engine calls [`Behavior::recovery`] with a reference to the error. If the
//! function returns a target, the engine drops the rest of the configuration
//! and runs no exit behavior. It then runs a transition from the top region to
//! the target: the effect of the target, the entry behaviors from the outermost
//! composite state inwards, and the completion events. The machine is then
//! active, and [`StateMachine::handle`] returns [`Failure::Execution`] with the
//! error that the failing behavior returned and `recovered` set to `true`. The
//! engine does not call [`Behavior::recovery`] if a handler or a completion
//! function fails, because the configuration is valid in these cases.
//!
//! The machine has no configuration while the engine enters the recovery
//! target. A behavior that fails in this transition leaves the machine
//! poisoned, and the failure holds the error of this behavior with `recovered`
//! set to `false`. The engine does not recover from it. A completion function
//! that fails in this transition does not poison the machine, and
//! [`StateMachine::handle`] returns [`Failure::Completion`] with its error. A
//! recovery target of the terminate pseudostate or of an exit point ends the
//! machine, as it does in a transition of a handler. The failure then has
//! `recovered` set to `false`, because the machine is not active, and
//! [`StateMachine::termination`] tells how it ended.
//!
//! The engine runs no exit behavior during recovery. A resource that an exit
//! behavior would release must be released by the recovery function or by the
//! entry behaviors of the recovery target.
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
//! composite state. A target that names a history, a choice or a submachine
//! state is a logic error. A debug build asserts this. A release build runs
//! the exit behaviors and the effect of the transition, and then ends the
//! transition at once. An initial transition has no exit behaviors. The
//! machine has then no configuration, and [`StateMachine::is_poisoned`]
//! returns `true`. The one exception is a history target: a release build
//! enters the composite state by default, as it does for a composite state
//! without history.

mod behavior;
mod driver;
mod wrapper;

#[cfg(doc)]
use crate::{Failed, Failure};

pub use behavior::Behavior;
pub use wrapper::{InitFailure, StateMachine, Uninitialized};

#[cfg(test)]
mod tests;
