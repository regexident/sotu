//! The engine for machines whose behavior can suspend.
//!
//! A machine runs in this module if it implements [`Behavior`]. The functions
//! of [`Behavior`] are `async fn`, so a behavior can wait, for example for a
//! timer or a message, and the step of the machine waits with it. Use this
//! module for a machine that has at least one `async` function. Use
//! [`blocking`](crate::blocking) for any other machine.

mod behavior;
mod driver;
mod wrapper;

pub use behavior::Behavior;
pub use wrapper::{InitFailure, StateMachine, Uninitialized};
