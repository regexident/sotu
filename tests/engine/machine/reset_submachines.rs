//! The machine of the scenarios of the reset of the submachines.
//!
//! The machine has one state and no submachine state. It overrides
//! `reset_submachines`, as a machine with submachine fields does, and appends a
//! record to its log in this function and in the entry behavior of its state.
//! The log shows how often the wrapper calls the function and when.

use std::vec::Vec;

use sotu::{Machine, Never, StateKind, StateNode, Target};

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) enum Phase {
    Idle,
}

#[derive(Default)]
pub(crate) struct Hangar {
    pub(crate) log: Vec<&'static str>,
}

impl Machine for Hangar {
    type State = Phase;
    type CompositeState = Never;
    type Choice = Never;
    type SubmachineEntry = Never;
    type History = ();
    type Event = ();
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

    fn choice_parent(choice: &Never) -> Option<Never> {
        match *choice {}
    }

    fn reset_submachines(&mut self) {
        self.log.push("reset_submachines");
    }
}

impl StateNode<Hangar> for Phase {
    fn parent(&self) -> Option<Never> {
        None
    }

    fn kind(&self) -> StateKind {
        StateKind::Simple
    }
}
