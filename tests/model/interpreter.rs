//! The interpreter: executes a [`Description`] with the rules of the
//! specification.
//!
//! The configuration is a list of the active states from the outermost down to
//! the leaf, and every question about the hierarchy is answered by walking
//! names. A transition segment has one shape in all cases: pop the active states
//! down to a depth, run the effect, and push the states of the path to the
//! target. Nothing here shares code with the planner or the drivers of the
//! library.

mod run;
mod segment;
mod settle;
