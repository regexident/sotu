//! Awaitable state machines.
//!
//! A machine is a type implementing [`IntoStateMachine`], which holds the
//! machine's shared storage. Its leaf states implement [`State`] and its
//! superstates implement [`Superstate`]. These traits mirror their
//! counterparts in [`blocking`](crate::blocking), except that every handler,
//! action, effect and hook returns a [`Future`] that the machine awaits. A step that
//! awaits can suspend, and dropping the future that drives the machine cancels
//! the step at its current await point.
//!
//! [`IntoStateMachine`] builds on [`Machine`](crate::Machine), which both modes
//! share and which names the state, event, context, exit point and effect types
//! of a machine and its initial target.
//!
//! This mode is available with the `async` feature. It needs neither an
//! allocator nor a particular executor, and the returned futures carry no
//! `Send` bound.
//!
//! [`IntoStateMachineExt::uninitialized_state_machine`] wraps the shared
//! storage in an [`UninitializedStateMachine`], and awaiting its `init` method
//! returns the [`InitializedStateMachine`] that handles events.
//! [`IntoStateMachineExt::state_machine`] wraps it in a [`StateMachine`]
//! instead, which initializes itself on first use. The prelude brings the
//! extension trait into scope but not the wrapper types, whose names equal
//! those of the blocking wrappers.
//!
//! A blocking machine never implements these traits, so a type is a machine
//! of exactly one mode and method calls through the prelude stay unambiguous.
//!
//! # Superstate chains
//!
//! [`Superstate::superstate`] differs from its blocking counterpart: it takes
//! the superstate by value and returns the parent with the same lifetime,
//! moving any storage borrowed from the active leaf state into the parent.
//! The blocking method borrows the superstate mutably, so walking up the
//! hierarchy holds one borrow per level. Awaiting while such a chain of
//! borrows is alive would take a recursive future, and a recursive future has
//! to be boxed, which requires an allocator. Consuming each superstate keeps
//! exactly one superstate alive at a time.
//!
//! [`State::superstate`] still borrows the leaf state, because the leaf
//! outlives every superstate built from it.
//!
//! # Cancellation
//!
//! The wrappers record their progress after every completed action, effect and
//! hook of an initialization, a transition or a termination. Each of them is a
//! resumable step. If the future of `init`, `handle`, `step` or `restart` is
//! dropped while it awaits one of them, the next of these calls completes the
//! interrupted work first. The interrupted action, effect or hook runs again
//! from its start, and a completed one never runs twice, which includes the
//! transition hooks that had already finished. The effect of a transition runs
//! again with the same value, and an initial effect is evaluated again from its
//! source instead of being replayed from a stored value. Dropping the
//! future while a handler or a dispatch hook is awaited loses the event,
//! because nothing is resumed for it. Progress is not part of the serialized
//! form of a machine.
//!
//! [`InitializedStateMachine::is_pending`] and [`StateMachine::is_pending`]
//! report whether interrupted work is recorded. Awaiting `resume` on either
//! wrapper completes that work without dispatching an event and returns the
//! termination record when the completed work terminated or completed the
//! machine. Completing the work does not restore the atomicity of the
//! interrupted step, because the machine could be observed after each action,
//! effect and hook that completed before the future was dropped.
//!
//! The completion events that a configuration change raises are processed in
//! resumable steps under the same rule: the `before_completion` hook, the
//! completion function and the `after_completion` hook are each recorded once
//! they complete, and the outcome of a completed completion function is kept,
//! so an interrupted `after_completion` hook never runs the function again. A
//! completion function that is interrupted at one of its await points runs
//! again from its start, so the code it ran before that await point runs a
//! second time.
//!
//! The table lists, for each kind of pending work, the steps that may have
//! completed before the interruption, in the order in which they run, and the
//! leaf that `state()` of either wrapper reports meanwhile.
//!
//! | Pending work | Steps that may have completed | `state()` reports |
//! |---|---|---|
//! | Initialization | the machine's initial effect, then entry actions, initial effects and entry point effects, outermost first | the initial leaf, whose outer levels may already be entered and inner levels not yet |
//! | Transition, before the swap | the `before_transition` hooks, then exit actions and exit-side effects, innermost first | the source leaf, some of whose levels may already be exited |
//! | Transition, after the swap | entry actions, initial effects and entry point effects, outermost first, then the `after_transition` hooks | the target leaf, some of whose levels may not yet be entered |
//! | Completion | the `before_completion` hook, the completion function, the `after_completion` hook | the leaf that the configuration change reached, every level of which is entered |
//! | Termination through an exit point | exit actions and the crossing's effects, innermost first | the source leaf, some of whose levels may already be exited |
//! | Termination through `Target::Terminate` | the exit actions below a crossed mount node and the crossing's effects, then the terminating transition's effect | the source leaf, some of whose levels may already be exited |
//!
//! A transition swaps the source leaf for the target leaf after its last exit
//! action or exit-side effect and before its first entry action. The `Option`
//! instance field of a mount level that has been exited is already `None`, and
//! that of a level that has been entered is already `Some`. A termination
//! through `Target::Terminate` releases the instances of the levels that stay
//! active in the same step that records the termination, so they are still
//! `Some` while it is pending.
//!
//! Reaching [`Target::Terminate`](crate::Target::Terminate) runs no transition
//! hook, and the effect of the transition is its only await point. As an
//! exception, an exit point handler that returns it also awaits the exit actions
//! of the levels below its mount node.
//!
//! # Examples
//!
//! The handlers of an awaitable machine are written as in the blocking mode,
//! and a handler or action that has to wait is an `async fn`. This sensor
//! samples a value on every tick. The tick event `()` is driven with `step`,
//! and `futures::executor::block_on` stands in for whatever executor the
//! application uses.
//!
//! ```
//! use futures::executor::block_on;
//! use sotu::prelude::*;
//!
//! struct Sensor {
//!     samples: Vec<u32>,
//! }
//!
//! /// Stand-in for a read that has to wait on hardware.
//! async fn read() -> u32 {
//!     core::future::ready(42).await
//! }
//!
//! #[state_machine(initial = State::sampling())]
//! impl Sensor {
//!     #[state]
//!     async fn sampling(&mut self) -> Outcome<Self> {
//!         let sample = read().await;
//!
//!         self.samples.push(sample);
//!
//!         Handled
//!     }
//! }
//!
//! block_on(async {
//!     let mut machine = Sensor { samples: Vec::new() }.state_machine();
//!
//!     machine.step(&mut ()).await;
//!     machine.step(&mut ()).await;
//!
//!     assert_eq!(machine.samples, [42, 42]);
//! });
//! ```

mod ext;
mod hook;
mod inner;
mod into_state_machine;
mod state;
mod state_machine;
mod superstate;

pub use ext::StateExt;
pub use ext::SuperstateExt;
pub use hook::CompletionHook;
pub use hook::DispatchHook;
pub use hook::TransitionHook;
pub use into_state_machine::IntoStateMachine;
pub use state::State;
pub use state_machine::InitializedStateMachine;
pub use state_machine::IntoStateMachineExt;
pub use state_machine::StateMachine;
pub use state_machine::UninitializedStateMachine;
pub use superstate::Superstate;
