//! What the model reports about a run: the calls of the behaviors, the
//! response, the failure and the configuration.

use super::description::{Event, Name};

/// The kind of a call in a trace.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum CallKind {
    /// A call of a handler.
    Event,
    Entry,
    Exit,
    Completion,
    Effect,
    /// A call of the function of a choice.
    Choice,
    /// A call of the recovery function. Its name is [`RECOVERY`].
    Recovery,
    /// The drop of state-local data. It is no behavior, and it is part of the
    /// trace because its place relative to the behaviors is observable.
    Dropped,
}

/// The name that the call of the recovery function carries.
pub const RECOVERY: Name = "recovery";

/// One entry of a trace.
///
/// The data is the value of the state-local data at the time of the call. It is
/// `None` for a state without data, and for the calls of an effect, of a choice
/// and of the recovery function.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct Call {
    pub kind: CallKind,
    pub name: Name,
    pub data: Option<u32>,
}

impl Call {
    pub const fn event(name: Name) -> Self {
        Self::of(CallKind::Event, name)
    }

    pub const fn entry(name: Name) -> Self {
        Self::of(CallKind::Entry, name)
    }

    pub const fn exit(name: Name) -> Self {
        Self::of(CallKind::Exit, name)
    }

    pub const fn completion(name: Name) -> Self {
        Self::of(CallKind::Completion, name)
    }

    pub const fn effect(name: Name) -> Self {
        Self::of(CallKind::Effect, name)
    }

    pub const fn choice(name: Name) -> Self {
        Self::of(CallKind::Choice, name)
    }

    pub const fn recovery() -> Self {
        Self::of(CallKind::Recovery, RECOVERY)
    }

    /// Returns the entry for the drop of the data `value` of the state `name`.
    pub const fn dropped(name: Name, value: u32) -> Self {
        Self::of(CallKind::Dropped, name).with_data(value)
    }

    pub const fn of(kind: CallKind, name: Name) -> Self {
        Self {
            kind,
            name,
            data: None,
        }
    }

    /// Returns this call with the data value `value`.
    pub const fn with_data(mut self, value: u32) -> Self {
        self.data = Some(value);

        self
    }

    /// Returns `true` if both calls call the same function, whatever the data.
    pub fn same_function(&self, other: &Self) -> bool {
        self.kind == other.kind && self.name == other.name
    }
}

/// The ways in which a root machine ends.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Termination {
    /// A final state in the top region was reached.
    Completed,
    /// A transition went to the terminate pseudostate.
    Terminated,
    /// A transition went to the exit point with this name.
    Exited(Name),
}

/// The positive results of `handle`.
#[derive(Clone, Eq, PartialEq, Debug)]
pub enum Response {
    Consumed,
    Transitioned,
    Discarded,
    Deferred(Event),
    Terminated,
}

/// The reason why a machine rejects an event.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Rejection {
    Terminated,
    Poisoned,
}

/// A failed call of `handle`. The error of a failed function is the call that
/// failed.
#[derive(Clone, Eq, PartialEq, Debug)]
pub enum Failure {
    Rejected { event: Event, reason: Rejection },
    Selection { error: Call, event: Event },
    Completion { error: Call },
    Execution { error: Call, recovered: bool },
}

/// A failed call of `init`, `reset` or the initial transition of a recovery.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct Failed {
    pub error: Call,
    pub recovered: bool,
}

/// The result of one operation and the calls that it made.
#[derive(Clone, Eq, PartialEq, Debug)]
pub struct Step<T, E> {
    pub result: Result<T, E>,
    pub trace: Vec<Call>,
}

/// A state that is active, with its state-local data.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct Active {
    pub name: Name,
    pub data: Option<u32>,
}

impl Active {
    pub const fn new(name: Name) -> Self {
        Self { name, data: None }
    }

    pub const fn with_data(mut self, value: u32) -> Self {
        self.data = Some(value);

        self
    }
}

/// The active states from the outermost down to the leaf.
///
/// If the leaf is a submachine state, `inside` is the configuration of its
/// child. The child is a machine in its own right, so its configuration has the
/// same shape. Every other configuration has no `inside`.
#[derive(Default, Clone, Eq, PartialEq, Debug)]
pub struct Configuration {
    pub active: Vec<Active>,
    pub inside: Option<Box<Configuration>>,
}

impl Configuration {
    /// Returns the configuration of a machine whose active states have these
    /// names and no data.
    pub fn of(names: &[Name]) -> Self {
        Self {
            active: names.iter().copied().map(Active::new).collect(),
            inside: None,
        }
    }

    /// Returns this configuration with `inside` as the configuration of the
    /// child of its leaf.
    pub fn with_inside(mut self, inside: Configuration) -> Self {
        self.inside = Some(Box::new(inside));

        self
    }

    /// Returns the name of the active leaf.
    pub fn leaf(&self) -> Option<Name> {
        self.active.last().map(|active| active.name)
    }

    /// Returns the names of the active states from the outermost down to the
    /// leaf.
    pub fn names(&self) -> Vec<Name> {
        self.active.iter().map(|active| active.name).collect()
    }
}
