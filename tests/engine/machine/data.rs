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
    Recovery,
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
    /// Adds one to the counter and consumes the event.
    Increment,
    /// Moves `Counting` to `Idle` with an effect.
    Stop,
    /// Moves `Counting` to `Counting` with a counter that starts at the value.
    Restart(u32),
    /// Moves `Counting` to an exit point with an effect.
    Quit,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) struct Moved;

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) struct Left;

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) struct Refused;

pub(crate) struct Tally {
    pub(crate) log: Log,
    pub(crate) refuse_exit: bool,

    /// The value of the counter in the recovery target, or `None` if the
    /// machine has no recovery function.
    pub(crate) recovery_value: Option<u32>,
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
    type Error = Refused;
    type EntryPoint = Never;
    type ExitPoint = Left;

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
