//! The machine of the scenarios of the data of a simple state.
//!
//! The machine has two states. `Idle` holds no data. `Counting` holds a
//! [`Counter`].

use sotu::{Machine, Never, StateKind, StateNode, Target};

use super::counter::{Counter, Log};

pub(crate) enum Phase {
    Idle,
    Counting(Counter),
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) enum Input {
    /// Moves `Idle` or `Counting` to `Counting` with a new counter that starts
    /// at the value.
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
