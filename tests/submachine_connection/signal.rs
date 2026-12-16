//! The events that the machines carry and the trace that they write.

/// The trace of a step. It is also the context of the machines.
pub(crate) type Trace = Vec<&'static str>;

/// Knocks on a door.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) struct Knock;

/// The events of a hall that its door does not carry.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) enum Command {
    /// Enters the doorway through the default entry of its door.
    Enter,
    /// Enters the doorway through the entry point `Ajar` of its door.
    EnterAjar,
    /// Enters the doorway through the entry point `Locked` of its door.
    EnterLocked,
    /// Leaves the doorway.
    Leave,
}
