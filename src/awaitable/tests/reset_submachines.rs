//! Tests of the call of [`Machine::reset_submachines`] by the wrapper.
//!
//! The machine in this file has one state and no submachine state. It
//! overrides `reset_submachines`, as a machine with submachine fields does, and
//! appends a record to its log in this function and in the entry behavior of its
//! state. The log shows how often the wrapper calls the function and when.

use std::vec;
use std::vec::Vec;

use super::{StateMachine, Uninitialized};
use crate::awaitable::Behavior;
use crate::awaitable::tests::pending::suspend;
use crate::{Machine, Never, Outcome, StateKind, StateNode, Target};

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
enum Phase {
    Idle,
}

#[derive(Default)]
struct Hangar {
    log: Vec<&'static str>,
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

impl Behavior for Hangar {
    async fn state_event<'ctx, 'data: 'ctx>(
        &mut self,
        _state: &mut Phase,
        _event: &(),
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, Never> {
        Ok(Outcome::Unhandled)
    }

    async fn composite_event<'ctx, 'data: 'ctx>(
        &mut self,
        composite: Never,
        _event: &(),
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, Never> {
        match composite {}
    }

    async fn state_entry<'ctx, 'data: 'ctx>(
        &mut self,
        _state: &mut Phase,
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Never> {
        suspend().await;
        self.log.push("idle.entry");

        Ok(())
    }

    async fn effect<'ctx, 'data: 'ctx>(
        &mut self,
        effect: Never,
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Never> {
        match effect {}
    }

    async fn choice<'ctx, 'data: 'ctx>(
        &mut self,
        choice: Never,
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Target<Self>, Never> {
        match choice {}
    }
}

/// Returns a machine that ran its initial transition, with a log that holds
/// only the records of the calls that the test makes afterwards.
fn started() -> StateMachine<Hangar> {
    let mut machine = Uninitialized::new(Hangar::default()).init(&mut ());

    machine.log.clear();

    machine
}

#[test]
fn init_resets_the_submachines_once_before_the_initial_transition() {
    let machine = Uninitialized::new(Hangar::default()).init(&mut ());

    assert_eq!(machine.log, vec!["reset_submachines", "idle.entry"]);
}

#[test]
fn try_init_resets_the_submachines_once_before_the_initial_transition() {
    let machine = Uninitialized::new(Hangar::default())
        .try_init(&mut ())
        .unwrap_or_else(|failure| match failure.error {});

    assert_eq!(machine.log, vec!["reset_submachines", "idle.entry"]);
}

// sotu[verify lifecycle.reset]
#[test]
fn reset_resets_the_submachines_once_before_the_initial_transition() {
    let mut machine = started();

    machine.reset(&mut ());

    assert_eq!(machine.log, vec!["reset_submachines", "idle.entry"]);
}

#[test]
fn try_reset_resets_the_submachines_once_before_the_initial_transition() {
    let mut machine = started();

    let result = machine.try_reset(&mut ());

    assert!(result.is_ok());
    assert_eq!(machine.log, vec!["reset_submachines", "idle.entry"]);
}
