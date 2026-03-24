//! Hierarchical state machines with the semantics of UML state machines.
//!
//! The crate is `no_std`, does not allocate and contains no `unsafe` code.

#![no_std]
#![forbid(unsafe_code)]
#![deny(missing_docs)]

#[cfg(test)]
extern crate std;

mod machine;
mod never;
mod outcome;
mod target;

pub use machine::{CompositeNode, HistoryKind, HistoryStore, Machine, StateKind, StateNode};
pub use never::Never;
pub use outcome::Outcome;
pub use target::Target;

#[cfg(test)]
mod tests;
