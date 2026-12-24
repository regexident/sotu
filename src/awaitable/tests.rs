//! Tests of the awaitable engine that use a machine of the unit tests.
//!
//! The scenarios of the engine are in the test crate `engine`.

#[path = "../../tests/engine/awaitable/pending.rs"]
mod pending;
mod start_drop_order;
