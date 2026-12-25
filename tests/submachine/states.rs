//! The machines of the tests of the submachine states that
//! `#[submachine_state]` generates.
//!
//! The macro `machines!` writes a washer and a dryer with their children. The
//! macro `docks!` writes a bay and its pump, which need composite states and
//! history.

#[macro_use]
mod docks;
#[macro_use]
mod machines;
