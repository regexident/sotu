//! The two lower machines of the nested fixture, with behaviors that suspend.
//! They have the states, the events and the trace entries of the blocking
//! machines of the blocking fixture.

pub type Log = Vec<&'static str>;

pub mod inner;
pub mod middle;
