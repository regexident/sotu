//! The machine of the scenarios of state data in history.
//!
//! The machine has the composite state `Shelf`, which records shallow history.
//! The simple state `Counting` holds a [`Counter`]. The destructor of the
//! counter appends the record [`Record::Dropped`] to the log that every
//! behavior of the machine writes to. The log shows when the data of a recorded
//! state dies, relative to the behaviors.
//!
//! The history store of the machine clones the state that it records. The
//! engine hands the store a reference, so the store decides how to keep the
//! state.

use core::cell::RefCell;
use std::rc::Rc;
use std::vec::Vec;

use sotu::{
    CompositeNode, HistoryKind, HistoryStore, Machine, Never, StateKind, StateNode, Target,
};

pub(crate) type Log = Rc<RefCell<Vec<Record>>>;

/// One call of a behavior or one drop of data, with the value of the counter
/// that the call saw.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) enum Record {
    Entry(u32),
    Event(u32),
    Exit(u32),
    Dropped(u32),

    /// The call of the choice function, which sees no counter.
    Choice,
}

/// The data of the state `Counting`.
pub(crate) struct Counter {
    pub(crate) value: u32,
    pub(crate) log: Log,
}

impl Counter {
    pub(crate) fn new(value: u32, log: &Log) -> Self {
        Self {
            value,
            log: Rc::clone(log),
        }
    }
}

impl Clone for Counter {
    fn clone(&self) -> Self {
        Self::new(self.value, &self.log)
    }
}

impl Drop for Counter {
    fn drop(&mut self) {
        self.log.borrow_mut().push(Record::Dropped(self.value));
    }
}

/// `Idle` is in the top region. `Resting` and `Counting` are in `Shelf`.
#[derive(Clone)]
pub(crate) enum Phase {
    Idle,
    Resting,
    Counting(Counter),
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) struct Shelf;

/// The choice in `Shelf`, which goes to `Idle`.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) struct Leave;

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) enum Input {
    /// Moves `Idle` to `Counting` with a counter that starts at the value.
    Start(u32),
    /// Adds one to the counter and consumes the event.
    Increment,
    /// Moves `Counting` to `Idle`.
    Stop,
    /// Moves `Counting` to the choice `Leave`, which goes to `Idle`.
    Through,
    /// Moves `Idle` to the history of `Shelf`.
    Resume,
}

/// The store of the history of `Shelf`, with one slot.
#[derive(Default)]
pub(crate) struct Shelves {
    slot: Option<Phase>,
}

impl HistoryStore<Ledger> for Shelves {
    fn record(&mut self, _composite: Shelf, state: &Phase) {
        self.slot = Some(state.clone());
    }

    fn take(&mut self, _composite: Shelf) -> Option<Phase> {
        self.slot.take()
    }
}

pub(crate) struct Ledger {
    pub(crate) log: Log,

    /// The value that the exit behavior of `Counting` adds to the counter.
    pub(crate) exit_adds: u32,
}

impl Machine for Ledger {
    type State = Phase;
    type CompositeState = Shelf;
    type Choice = Leave;
    type SubmachineEntry = Never;
    type History = Shelves;
    type Event = Input;
    type Context<'ctx, 'data: 'ctx> = ();
    type Effect = Never;
    type Error = Never;
    type EntryPoint = Never;
    type ExitPoint = Never;

    fn initial() -> Target<Self> {
        Target::state(Phase::Idle)
    }

    fn entry_point(entry_point: Never) -> Target<Self> {
        match entry_point {}
    }

    fn choice_parent(_choice: &Leave) -> Option<Shelf> {
        Some(Shelf)
    }
}

impl StateNode<Ledger> for Phase {
    fn parent(&self) -> Option<Shelf> {
        match self {
            Self::Idle => None,
            Self::Resting | Self::Counting(_) => Some(Shelf),
        }
    }

    fn kind(&self) -> StateKind {
        StateKind::Simple
    }
}

impl CompositeNode<Ledger> for Shelf {
    fn parent(self) -> Option<Self> {
        None
    }

    fn initial(self) -> Target<Ledger> {
        Target::state(Phase::Resting)
    }

    fn history(self) -> Option<HistoryKind> {
        Some(HistoryKind::Shallow)
    }

    fn history_default(self) -> Option<Target<Ledger>> {
        None
    }
}
