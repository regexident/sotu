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
//! transitions, completion events, termination, resume, reset, failures and
//! recovery are the rules that the module documentation of
//! [`blocking`](crate::blocking) states. This documentation describes only what
//! is different.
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
//! # Futures
//!
//! The engine allocates nothing and boxes no future. The future of a step holds
//! the futures of the functions that it awaits, one at a time. The futures have
//! no `Send` bound. The compiler finds out whether the future of a step for a
//! concrete machine is `Send`.

mod behavior;
mod driver;
mod wrapper;

pub use behavior::Behavior;
pub use wrapper::{InitFailure, StateMachine, Uninitialized};

#[cfg(test)]
mod tests;
