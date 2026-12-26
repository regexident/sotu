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
    /// Enters the doorway through the entry point of its door that the value
    /// names.
    EnterAt(Point),
    /// Leaves the doorway.
    Leave,
}

/// The entry points of a door that the command `EnterAt` names.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) enum Point {
    /// Returns the initial target of the door.
    Initial,
    /// Goes to a state in a composite state of the door.
    Latch,
    /// Goes to the history of the composite state.
    Recall,
    /// Goes to a choice of the door.
    Route,
    /// Goes to the terminate pseudostate.
    Stop,
}

/// Closes a lid.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) struct Close;

/// Jams a lid, so that it cannot close.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) struct Jam;

/// Seals a lid, so that it reaches its final state.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) struct Seal;

/// Makes the handler of a lid fail.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) struct Break;

/// Latches a lid, so that its completion function leaves through an exit
/// point.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) struct Latch;

/// Sorts a lid, so that its completion function goes to a choice that returns
/// an exit point.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) struct Sort;

/// Presses the button of a cell.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) struct Press;

/// Makes the handler of a cell fail.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) struct Hit;

/// Locks a cell, so that its completion function leaves through an exit point.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) struct Lock;

/// The events of a tower that its shaft does not carry.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) enum Task {
    /// Enters `Hold` through the default entry of its shaft.
    Enter,
    /// Enters `Hold` through the entry point `Low` of its shaft.
    EnterLow,
}

/// The events of a washer that its lid does not carry.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) enum Order {
    /// Enters `Filling`, which runs the front lid.
    Fill,
    /// Enters `Draining`, which runs the back lid.
    Drain,
}

/// Sends a gate through its exit point.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) struct Go;

/// Sends a gate to a choice that returns its exit point.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) struct Branch;

/// The events of a pier that its gate does not carry.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) enum Berthing {
    /// Enters `Dock`, which is inside the composite state with shallow
    /// history.
    Dock,
    /// Enters `Slip`, which is inside the composite state with deep history.
    Slip,
    /// Enters the shallow history of `Quay`.
    Quay,
    /// Enters the deep history of `Mole`.
    Mole,
}
