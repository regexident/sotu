//! A reference interpreter of the specified state machine semantics.
//!
//! The model executes a [`Description`] of a machine and reports, for each
//! operation, the response, the trace of the behavior calls and the resulting
//! configuration. It is independent of the planner and the drivers of the
//! library, so a test that compares an engine with the model checks the engine
//! against a second reading of the rules.
//!
//! A test crate includes the model with `mod model;`. The module is a
//! directory with a `mod.rs` file because a file in "tests/" next to the test
//! crates would build as a test crate of its own.

mod description;
mod inconsistency;
mod interpreter;
mod observation;
mod validation;
mod vertex;

pub use description::{
    Answer, Branch, Condition, Counting, Data, Destination, Event, Name, Reply, Rule, Target,
};
pub use inconsistency::Inconsistency;
pub use interpreter::Model;
pub use observation::{
    Active, Call, CallKind, Configuration, Failed, Failure, Rejection, Response, Step, Termination,
};
pub use vertex::{Child, Description, History, HistoryKind, Vertex, VertexKind};
