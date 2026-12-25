//! The machines of the tests of the entry points and the exit points of
//! generated machines.
//!
//! The macros `hall!`, `washer!`, `pier!` and `tower!` write the machines of the
//! entry points, the exit points, the history around a submachine state and the
//! nested connection points.

pub(crate) mod signal;

#[macro_use]
mod hall;
#[macro_use]
mod pier;
#[macro_use]
mod tower;
#[macro_use]
mod washer;
