//! Hierarchical state machines with the semantics of UML state machines.
//!
//! The crate is `no_std`, does not allocate and contains no `unsafe` code.

#![no_std]
#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod never;

pub use never::Never;
