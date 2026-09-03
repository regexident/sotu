//! The items that most code that defines or drives a machine needs.
//!
//! Import them with `use sotu::prelude::*;`. The prelude includes the five
//! variants of [`Outcome`], so that a handler can write `Transition(target)`
//! and `Handled` without a path.
//!
//! With the `macros` feature, the prelude also includes the derive macro
//! `Event` and the attribute macros `state_machine`, `state`, `composite_state`,
//! `final_state`, `choice` and `effect`.
//!
//! The traits [`StateNode`](crate::StateNode),
//! [`CompositeNode`](crate::CompositeNode) and
//! [`HistoryStore`](crate::HistoryStore) are not in the prelude. A
//! hand-written machine imports them from the crate root.
//!
//! # Examples
//!
//! ```
//! use sotu::prelude::*;
//!
//! fn answer<M: Machine>(target: Target<M>, selector: u8) -> Outcome<M> {
//!     match selector {
//!         0 => Handled,
//!         1 => Unhandled,
//!         2 => Defer,
//!         3 => Transition(target),
//!         _ => LocalTransition(target),
//!     }
//! }
//! ```

pub use crate::Outcome::{Defer, Handled, LocalTransition, Transition, Unhandled};
pub use crate::{Failure, Machine, Never, Outcome, Response, Target, Termination};

#[cfg(feature = "macros")]
pub use crate::{Event, choice, composite_state, effect, final_state, state, state_machine};

#[cfg(test)]
mod tests;
