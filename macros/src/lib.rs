//! Procedural macros for `sotu`.
//!
//! This crate generates state machines from annotated `impl` blocks. Depend on
//! the `sotu` crate and keep its `macros` feature enabled. Do not depend on this
//! crate directly, because its version must match the version of `sotu`.

#![forbid(unsafe_code)]
#![deny(missing_docs)]
