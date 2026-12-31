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
//! # Deferred events
//!
//! If a handler answers [`Outcome::Defer`](crate::Outcome::Defer), the
//! selection ends. This is also true for each other answer except `Unhandled`.
//! The engine runs no behavior, and the configuration does not change. [`StateMachine::handle`]
//! returns [`Response::Deferred`](crate::Response::Deferred) with the event, by
//! value and without a copy. A state that is nearer to the active leaf has a
//! higher priority, so the transition or the `Handled` answer of a substate
//! hides the `Defer` of a containing state, and the `Defer` of a substate hides
//! the transition of a containing state.
//!
//! The machine has no event pool and does not send a deferred event again. The
//! caller stores the event, for example in a fixed-size array. Each response
//! tells the caller whether the configuration can have changed. After a call
//! that returned [`Response::Transitioned`](crate::Response::Transitioned), the
//! caller sends the stored events again. The documentation of
//! [`Response`](crate::Response) has an example.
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
//! engine runs the effect of the transition and no exit behavior. The
//! exception is the continuation of a submachine state that maps an exit point
//! of its child to the terminate pseudostate. The engine then runs the exit
//! behaviors of the child and the exit behavior of the submachine state, and no
//! other exit behavior.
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
//! active, terminated and poisoned. The engine ends the current run, if there
//! is one, without a call of an exit behavior, as "End of a run" says. It then
//! runs the initial transition as [`Uninitialized::try_init`] does. The data
//! of the machine keeps the changes that the earlier behaviors made.
//!
//! # End of a run
//!
//! A run starts with the initial transition, or with
//! [`Uninitialized::resume`]. It ends when the machine terminates, when a
//! failure poisons the machine, when the future of an awaitable step drops
//! before the step is complete, and when a reset starts the next run. At its
//! end, the engine drops these values, without a call of an exit behavior:
//!
//! 1. The leaf that the machine holds, active or kept, as "Choices" says. If
//!    it is a submachine state, the leaf in the field of its child drops first,
//!    active or recorded. The same rule applies inward for each active child.
//! 2. Each other leaf that the step holds.
//! 3. The history slots of the root machine, in the order in which the machine
//!    declares them.
//! 4. The values that stay in each submachine field: its leaf or record, then
//!    its history slots, then the fields of the child in the same way. The
//!    macros reset the fields in the order of the submachine states.
//!
//! A direct transition to the terminate pseudostate exits no state, so the
//! active leaves drop after its effect. A child that only
//! [`Submachine::resume`] made active, and whose submachine state is not the
//! leaf of its parent, drops with the fields in the last item.
//!
//! After the end of a run, no slot holds a record, no field holds a leaf or a
//! record, and [`Submachine::state`] returns `None` for each field. A child has
//! no run of its own. If a child reaches a final state or an exit point, this
//! does not end the run, and it does not clear the record or the history of the
//! child.
//!
//! A drop of the [`StateMachine`] value runs no behavior. It drops the data of
//! the machine with its submachine fields first, then the leaf, and then the
//! history.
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
//! - An exit behavior, the effect function, a choice function or an entry
//!   behavior fails during a transition, also in a transition that a
//!   completion function selected. The engine calls no further function,
//!   except [`Behavior::recovery`] and the functions that run after it.
//!   [`StateMachine::handle`] returns [`Failure::Execution`]. If the machine
//!   has no recovery function, the field `recovered` is `false` and the
//!   machine is poisoned.
//!
//! A poisoned machine has no configuration and no record. Its
//! [`StateMachine::state`] returns `None`, and its
//! [`StateMachine::is_poisoned`] returns `true`. It returns each event in
//! [`Failure::Rejected`] with
//! [`Rejection::Poisoned`](crate::Rejection::Poisoned) and calls no function.
//! To put a poisoned machine back to work, call [`StateMachine::try_reset`].
//! To leave it, drop it, or call [`StateMachine::into_inner`] to get the data
//! of the machine.
//!
//! The engine does not handle a panic of a behavior. If the caller catches the
//! panic, the configuration of the machine is unspecified. Call
//! [`StateMachine::try_reset`] before you use the machine again.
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
//! The machine that selected the failing transition receives the failure. A
//! failure while a parent enters or exits a child is a failure of the
//! transition of the parent. If an exit behavior, the effect function, a choice
//! function or an entry behavior fails, and this machine did not recover yet in
//! the step, these actions follow:
//!
//! 1. The engine drops the configuration, innermost first, and runs no exit
//!    behavior.
//! 2. It calls [`Behavior::recovery`] with a reference to the error. The
//!    function therefore finds no state of the failed configuration.
//! 3. If the function returns a target, the engine runs a transition from the
//!    top region to the target: the effect of the target, the entry behaviors
//!    from the outermost composite state inwards, and the completion events.
//!
//! All leaves that the step holds drop before the recovery function runs. In
//! each machine, the active configuration or the kept leaf drops first, and
//! then a leaf that the step made or copied from a slot and did not enter. The
//! leaves of a child drop before the configuration of its parent. A kept
//! submachine state drops alone, and the record of its child stays.
//!
//! After the recovery transition, the machine is active, and
//! [`StateMachine::handle`] returns [`Failure::Execution`] with the error that
//! the failing behavior returned and `recovered` set to `true`. If the function
//! returns no target, the machine has no configuration. A child then reports
//! the failure to its parent, and the transition of the parent fails. A root
//! machine is poisoned. The engine does not call [`Behavior::recovery`] if a
//! handler or a completion function fails, because the configuration is valid
//! in these cases.
//!
//! Each machine recovers at most once in a step. A step can run more than one
//! recovery function: a child recovers, and then a transition of its parent
//! fails. This is also the case if the child recovers into a final state of its
//! top region and the completion transition of the submachine state fails. The
//! failure then holds the last error, and `recovered` is `true` only if the
//! root machine is active. Each earlier error went to a recovery function. If
//! the caller needs the earlier errors, store them in the recovery function.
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
//! An exit point of a child does not end the root machine. If the recovery of
//! a child ends at an exit point, the parent runs the continuation of this
//! exit point, and the recovery function of the parent does not run. If the
//! recovery entered a leaf and exited it on the way to the exit point, this
//! leaf is the record of the child. If not, the child has no record. The
//! failure holds the error of the child. Its field `recovered` is `true` if
//! the root machine is active after the continuation. If a behavior of the
//! continuation fails, the parent recovers, and the failure holds this later
//! error.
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
//! # Choices
//!
//! A target can name a choice. The engine resolves the choice when the
//! transition reaches it. It exits the states up to the boundary between the
//! source and the composite state that contains the choice, runs the effect of
//! the transition, and enters the composite states down to the one that
//! contains the choice. Then it calls [`Behavior::choice`]. The function sees
//! each change that the earlier behaviors of the transition made to the data
//! of the machine.
//!
//! The target that the function returns, with its effect, is the next segment
//! of the transition. The choice is its source. The segment can stay inside the
//! composite state that contains the choice. It can also leave this composite
//! state. The engine then exits it, and each further state up to the new
//! boundary, before it runs the effect of the segment. If the target is the
//! composite state itself, the engine exits it and enters it again. The next
//! segment can go to another choice, to an exit point or to the terminate
//! pseudostate. The segment after a choice that goes to the terminate
//! pseudostate exits no state. The segment before the choice already exited the
//! states that it leaves.
//!
//! An initial transition and a completion transition can also go to a choice.
//! A local transition of a composite state to a choice that this composite
//! state contains does not exit the composite state. If a choice function
//! returns an error, the failure is a failure during a transition, as for an
//! effect.
//!
//! A chain of choices that never ends is a logic error. The chain never ends if
//! the choice functions keep returning choices, for example if a choice
//! function returns its own choice. A chain can also go through a history
//! target and never end, as "History" says. The engine cannot assert this,
//! because a choice function can return its own choice after an effect changed
//! the data that it reads. Neither a debug build nor a release build returns
//! from the step.
//!
//! The state-local data of a leaf that a transition exits drops right after the
//! exit behavior of the leaf, before the next function of the machine. A machine
//! with exit points is different, because a submachine keeps the leaf as its
//! record there. In such a machine, a transition that can still end at an exit
//! point keeps the leaf, also if the machine is not a submachine. Its target is
//! an exit point or a choice, or the entry of its target reaches one of them.
//! The entry follows initial transitions, default history targets and the
//! records of history, as "History" says. The data then drops when the
//! transition enters its next leaf, before the entry behavior of that leaf, or
//! when the transition ends without one. If the transition ends at an exit
//! point, the leaf of a child becomes its record, and the leaf of a root
//! machine drops at the end of the run. If a behavior fails, the kept leaf
//! drops before the recovery function runs. No function receives a kept leaf.
//!
//! # History
//!
//! A composite state with history has one slot in the history store. The slot
//! holds a record: a leaf with its data, or nothing. A transition to the
//! history of the composite state reads the record and enters the composite
//! state again at this leaf.
//!
//! The engine makes a record directly after the exit behavior of the leaf, so
//! the record holds the data of the leaf as this behavior left it. All composite
//! states that one transition records receive the same leaf. If the exit
//! behavior of the leaf fails, or the caller drops the step while it runs, the
//! transition makes no record, and the slots keep what they held. A new record
//! replaces the older one, and the data of the older record drops then.
//!
//! The engine makes a record in these cases:
//!
//! - A transition exits the composite state. This holds for each kind of
//!   transition.
//! - A transition can end at an exit point. Its target is an exit point or a
//!   choice, or the entry of its target can reach one of them. A choice can
//!   pick an exit point. Each composite state with history that contains the
//!   leaf records it, also a composite state that the first segment does not
//!   leave. The exit point exits these composite states when the leaf no longer
//!   exists, so the engine cannot record it then. A composite state also
//!   records the leaf if the choice picks a target that does not leave it.
//! - A transition goes to the history of the composite state that is its
//!   boundary. The composite state stays active, and it records the leaf. The
//!   restoration that follows reads this record.
//!
//! The entry of a composite state runs its initial transition, and the entry of
//! a history target runs the default history target, the initial transition or
//! the recorded leaf. The initial transition and the default history target can
//! go to an exit point or to a choice. The engine follows these targets when it
//! makes the records. It cannot know which target the choice function returns,
//! so it can record a composite state that the transition does not leave.
//!
//! A history target reads the record of its composite state. If this composite
//! state contains the leaf, the record is the leaf. If it does not, the record
//! is the one of an earlier transition, and the engine reads it from the slot.
//!
//! A transition to the terminate pseudostate exits no state and makes no
//! record. The completion of the top region makes no record. The continuation
//! of a submachine state that goes to the terminate pseudostate exits the child
//! and the submachine state first, and the history of the child records its
//! leaf. The history of this machine records nothing.
//!
//! A step that fails and recovers keeps the records that it made before. A
//! record above the boundary then holds the leaf of this step, although its
//! composite state did not exit. The end of a run empties every slot, as "End
//! of a run" says, and [`Uninitialized::resume`] starts with empty slots.
//!
//! A transition to [`Target::history`](crate::Target::history) of the composite
//! state C enters C, and the entry behavior of C runs. The engine then reads
//! the record of C from the slot of C. These rules select the next target:
//!
//! - If the slot is empty, or if the record is a final state that is directly
//!   in C, the engine enters the default history target of C. If C has no
//!   default history target, the engine runs the initial transition of C.
//! - For shallow history, if the recorded leaf is directly in C, the engine
//!   enters the leaf with its data. If the leaf is deeper, the engine enters by
//!   default the composite state that is directly in C and contains the leaf.
//!   Its entry behavior and its initial transition run. The engine does not use
//!   the record for the deeper levels. This holds also for a final state in a
//!   composite state below C.
//! - For deep history, the engine enters the composite states between C and the
//!   recorded leaf, outermost first, and then the leaf with its data. No
//!   initial transition runs. If the recorded leaf is a final state in a
//!   composite state below C, the engine enters this composite state by
//!   default instead. Its entry behavior and its initial transition run.
//!
//! The restore does not change the slot of C. If the engine enters the recorded
//! leaf, it enters a copy of the record. If it enters a composite state below C
//! by default, it makes no copy. The record stays until a later step records C
//! again, or until the run ends. After a restore of a leaf, the record and the
//! active leaf therefore exist at the same time, each with its own data. A
//! change of the data of the active leaf does not change the record. A value
//! that has an effect when it drops, for example a guard, drops once for each
//! copy.
//!
//! The history of C therefore gives the leaf that C recorded last. In most
//! cases, this is the leaf of the last exit of C. It is not always the state
//! that was active most recently. A recovery drops the configuration and runs
//! no exit behavior, so this drop records nothing. For example, a restore
//! enters the recorded leaf, the machine moves to another state in C, and a
//! failure abandons C. The next history of C then gives the older leaf, with
//! the data of its record, and not the state that was active last. If the slot
//! is empty, the history of C enters by default.
//!
//! The record of a submachine is not a copy. A deep history restore moves it
//! into the configuration of the child. The record is therefore lost if the
//! entry behavior of the submachine state fails, or if a behavior of the child
//! fails while the child enters. It is also lost if the parent later abandons
//! the restored child without an exit. The history of C can still hold the
//! submachine state. The next deep history then enters the submachine state,
//! and the child enters by default.
//!
//! If a choice below a composite state that the engine enters by default always
//! returns the history of C, the chain of choices never ends. A chain of
//! choices that never ends is a logic error.
//!
//! The history target belongs to the region of C. Two kinds of transition to it
//! have C as their boundary: a transition from a state inside C, and a local
//! transition of C. In these cases C stays active, and it runs neither its exit
//! behavior nor its entry behavior. The transition records C with the leaf that
//! it exits, so the restoration enters this leaf again. A transition from C
//! itself exits C and enters it again. It restores the leaf that this exit
//! recorded.
//!
//! A history target of a composite state without history is a logic error. A
//! debug build asserts this. A release build enters the composite state by
//! default.
//!
//! A machine that has history needs a
//! [`HistoryStore`](crate::HistoryStore) that copies the leaf into each slot,
//! and out of the slot for each restore of a leaf. The state data of such a
//! machine therefore needs `Clone`. A machine without
//! history uses `()` as its store and needs no `Clone`.
//!
//! # Submachine states
//!
//! If the active leaf is a submachine state, the engine calls
//! [`Behavior::submachine_dispatch`] before it selects a transition, so the
//! child of the state selects first. Only if the child does not handle the
//! event, the engine offers it to the handler of the submachine state and then
//! to the composite states that contain it. The functions
//! [`Behavior::submachine_enter`], [`Behavior::submachine_exit`] and
//! [`Behavior::submachine_completed`] do the other operations of a submachine
//! state. A machine that has a submachine state implements the four functions
//! with the operations of [`submachine::blocking`](crate::submachine::blocking),
//! and the module [`submachine`](crate::submachine) describes the results.
//!
//! A target that names a submachine state enters the child by default, also if
//! a shallow history restores the state. A deep history that restores the
//! state enters the child at its record, which is the leaf that the child had
//! when the parent exited it, or when the child went to an exit point. A
//! target that [`Target::submachine`](crate::Target::submachine) made enters
//! the child by default or through an entry point of the child. The engine
//! gives each of these to [`Behavior::submachine_enter`], as a case of
//! [`Entrance`](crate::submachine::Entrance). A machine that has no submachine
//! state does not implement this function. A debug build asserts if such a
//! machine has a target of this kind. A release build ends the machine.
//!
//! The continuation of a submachine state can map an exit point of the child to
//! a deep history that restores this submachine state. The child then enters at
//! its record. If the completion transition of this leaf goes to the same exit
//! point each time, the step repeats these actions without an end. This is a
//! logic error, although no choice takes part. The engine cannot assert it,
//! because the completion function can give a different answer after a behavior
//! changed the data that it reads. Neither a debug build nor a release build
//! returns from the step.

mod behavior;
pub(crate) mod driver;
mod wrapper;

#[cfg(doc)]
use crate::{Failed, Failure, Submachine};

pub use behavior::Behavior;
pub use wrapper::{InitFailure, StateMachine, Uninitialized};
