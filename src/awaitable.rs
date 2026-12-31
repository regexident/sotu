//! The engine for machines whose behavior can suspend.
//!
//! A machine runs in this module if it implements [`Behavior`]. The functions
//! of [`Behavior`] are `async fn`, so a behavior can wait, for example for a
//! timer or a message, and the step of the machine waits with it. Use this
//! module for a machine that has at least one `async` function. Use
//! [`blocking`](crate::blocking) for any other machine.
//!
//! The module has the same three types as [`blocking`](crate::blocking). An
//! [`Uninitialized`] value holds the data of the machine and has no
//! configuration. Its `init` method runs the initial transition and returns a
//! [`StateMachine`], which holds the data and the active leaf state. The
//! methods `init`, `try_init`, `handle`, `reset` and `try_reset` are `async
//! fn`. The other methods are not.
//!
//! # Equivalence with the blocking engine
//!
//! The awaitable engine calls the functions of a machine in the same order as
//! the blocking engine, with the same arguments, and it returns the same
//! responses and failures. A machine that always finishes its functions without
//! a suspension has the same trace in both modes. The rules for selection,
//! deferred events, transitions, completion events, termination, resume, reset,
//! failures and recovery are the rules that the module documentation of
//! [`blocking`](crate::blocking) states. This documentation describes only what
//! is different.
//!
//! This holds for logic errors too. A chain of choices that never ends is a
//! logic error in both engines, also if the chain goes through a history
//! target. The section "History" of [`blocking`](crate::blocking) describes
//! this case. A deep history continuation that enters a child again without an
//! end is also a logic error, as the section "Submachine states" of
//! [`blocking`](crate::blocking) says. In this engine, the future of such a
//! step never completes. If no function that the step calls suspends, a call of
//! `poll` never returns.
//!
//! # Steps that take time
//!
//! A step takes time in this engine, because a function can suspend. The
//! engine awaits each function before it calls the next one, so the functions
//! of one step never run at the same time. The future that
//! [`StateMachine::handle`] returns borrows the machine mutably until the step
//! is complete. The caller cannot offer another event to the machine before
//! that, so each step runs to completion before the next event.
//!
//! A function of the machine that suspends has no effect on the order of the
//! calls. The engine calls the function once, and it polls the future of the
//! function until the future finishes.
//!
//! # Dropped steps
//!
//! The caller can drop the future of `handle` or `reset` before it is
//! complete. The step then stops at the suspension point, and the engine cannot
//! resume it, because a step that stops half way has no stable configuration.
//! The machine is poisoned: it has no configuration and did not end. The
//! status is the one of a failed step without recovery, and `reset` is the way
//! out of it. The data of the machine stays as the completed functions left
//! it, because no function undoes the work of an earlier function.
//!
//! A step owns the active leaf from its first poll until it ends. The future
//! takes the leaf out of the wrapper and gives it back when the step has a
//! stable configuration. This includes a step with a failed selection or a
//! failed completion function. If the caller drops the future before that, the
//! run of the machine ends, and the machine has no leaf and no termination.
//! This is the poisoned status, so the engine needs no flag for it. A machine
//! between two calls is therefore in one stable configuration, or it is
//! terminated, or it is poisoned. A future that nobody polled has not taken the
//! leaf, so it changes nothing.
//!
//! The end of the run drops the leaf and every record when the future drops,
//! as "End of a run" of the [blocking module](crate::blocking) says. Each
//! other value that the future holds drops with the future, before the leaf.
//! Examples are a target that the step did not enter yet, and a value that a
//! suspended function call owns.
//!
//! # Submachine states
//!
//! The functions [`Behavior::submachine_dispatch`],
//! [`Behavior::submachine_enter`], [`Behavior::submachine_exit`] and
//! [`Behavior::submachine_completed`] do the operations of a submachine state.
//! A machine that has a submachine state implements them with the operations of
//! [`submachine::awaitable`](crate::submachine::awaitable), and the module
//! [`submachine`](crate::submachine) describes the results. The child of the
//! submachine state is a blocking machine or an awaitable machine. A step that
//! the caller drops while a function of the child waits poisons the root
//! machine, because the leaf of the child is a part of the leaf of the parent.
//!
//! # Futures
//!
//! The engine allocates nothing and boxes no future. The future of a step holds
//! the futures of the functions that it awaits, one at a time. The futures have
//! no `Send` bound. The compiler finds out whether the future of a step for a
//! concrete machine is `Send`.

mod behavior;
pub(crate) mod driver;
mod wrapper;

pub use behavior::Behavior;
pub use wrapper::{InitFailure, StateMachine, Uninitialized};
