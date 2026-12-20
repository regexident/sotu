//! Tests of a parent that leaves the child of a submachine state through an exit
//! point of the child.
//!
//! The machines are written by hand with the public items of the library. Every
//! behavior of the machines writes its name to the context, so each test
//! compares the complete trace of a step.

mod leaver;
mod top;

/// The trace of a step. It is also the context of the machines.
type Log = Vec<&'static str>;
