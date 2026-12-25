//! The machine of the scenarios of the data of a simple state.
//!
//! The machine has two states. `Idle` holds no data. `Counting` holds a
//! [`Counter`], whose destructor appends the record [`Record::Dropped`] to the
//! log that every behavior of the machine writes to. The log therefore shows
//! the moment at which the data dies, relative to the behaviors.

use core::cell::RefCell;
use std::rc::Rc;
use std::vec::Vec;

use sotu::{Machine, Never, StateKind, StateNode, Target};

pub(crate) type Log = Rc<RefCell<Vec<Record>>>;

/// One call of a behavior or one drop of data, with the value of the counter
/// that the call saw.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) enum Record {
    Entry(u32),
    Event(u32),
    Completion(u32),
    Exit(u32),
    Effect,
    Dropped(u32),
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

impl Drop for Counter {
    fn drop(&mut self) {
        self.log.borrow_mut().push(Record::Dropped(self.value));
    }
}

pub(crate) enum Phase {
    Idle,
    Counting(Counter),
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) enum Input {
    /// Moves `Idle` to `Counting` with a counter that starts at the value.
    Start(u32),
    /// Moves `Counting` to `Idle` with an effect.
    Stop,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) struct Moved;

pub(crate) struct Tally {
    pub(crate) log: Log,
}

impl Machine for Tally {
    type State = Phase;
    type CompositeState = Never;
    type Choice = Never;
    type SubmachineEntry = Never;
    type History = ();
    type Event = Input;
    type Context<'ctx, 'data: 'ctx> = ();
    type Effect = Moved;
    type Error = Never;
    type EntryPoint = Never;
    type ExitPoint = Never;

    fn initial() -> Target<Self> {
        Target::state(Phase::Idle)
    }

    fn entry_point(entry_point: Never) -> Target<Self> {
        match entry_point {}
    }

    fn choice_parent(choice: &Never) -> Option<Never> {
        match *choice {}
    }
}

impl StateNode<Tally> for Phase {
    fn parent(&self) -> Option<Never> {
        None
    }

    fn kind(&self) -> StateKind {
        StateKind::Simple
    }
}
