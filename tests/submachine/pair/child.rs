//! The child of the submachine states of the pair.
//!
//! ```plain
//! initial: Region, effect "child.initial"
//!
//! Region (initial: Leaf, effect "region.initial")
//!   Leaf
//! ```
//!
//! Every behavior writes its name to the context, so a test reads the whole
//! trace of a step.

use sotu::blocking::Behavior;
use sotu::prelude::*;
use sotu::{CompositeNode, HistoryKind, StateKind, StateNode, SubEvent};

use crate::Trace;

/// The event type of the two machines of the pair.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Event {
    /// No state of the child handles it.
    Ping,
    /// The event map of `DockB` turns it into `Ping` for the child.
    Poke,
    /// `Idle` of the parent goes to `DockA`.
    ToA,
    /// `Idle` of the parent goes to `DockB`.
    ToB,
}

/// The map `Probe` gives each event to the child without a change.
impl SubEvent<Event> for Event {
    fn project(event: Event) -> Result<Self, Event> {
        Ok(event)
    }

    fn embed(self) -> Event {
        self
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum State {
    Leaf,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Composite {
    Region,
}

#[derive(Default, Debug)]
pub struct Child;

impl Machine for Child {
    type State = State;
    type CompositeState = Composite;
    type Choice = Never;
    type SubmachineEntry = Never;
    type History = ();
    type Event = Event;
    type Context<'ctx, 'data: 'ctx> = Trace;
    type Effect = &'static str;
    type Error = Never;
    type EntryPoint = Never;
    type ExitPoint = Never;

    fn initial() -> Target<Self> {
        Target::composite(Composite::Region).with("child.initial")
    }

    fn entry_point(entry_point: Never) -> Target<Self> {
        match entry_point {}
    }

    fn choice_parent(choice: &Never) -> Option<Composite> {
        match *choice {}
    }
}

impl StateNode<Child> for State {
    fn parent(&self) -> Option<Composite> {
        Some(Composite::Region)
    }

    fn kind(&self) -> StateKind {
        StateKind::Simple
    }
}

impl CompositeNode<Child> for Composite {
    fn parent(self) -> Option<Self> {
        None
    }

    fn initial(self) -> Target<Child> {
        Target::state(State::Leaf).with("region.initial")
    }

    fn history(self) -> Option<HistoryKind> {
        None
    }

    fn history_default(self) -> Option<Target<Child>> {
        None
    }
}

impl Behavior for Child {
    fn state_event(
        &mut self,
        _state: &mut State,
        _event: &Event,
        context: &mut Trace,
    ) -> Result<Outcome<Self>, Never> {
        context.push("leaf.event");

        Ok(Unhandled)
    }

    fn composite_event(
        &mut self,
        _composite: Composite,
        _event: &Event,
        context: &mut Trace,
    ) -> Result<Outcome<Self>, Never> {
        context.push("region.event");

        Ok(Unhandled)
    }

    fn state_entry(&mut self, _state: &mut State, context: &mut Trace) -> Result<(), Never> {
        context.push("leaf.entry");

        Ok(())
    }

    fn composite_entry(&mut self, _composite: Composite, context: &mut Trace) -> Result<(), Never> {
        context.push("region.entry");

        Ok(())
    }

    fn effect(&mut self, effect: &'static str, context: &mut Trace) -> Result<(), Never> {
        context.push(effect);

        Ok(())
    }

    fn choice(&mut self, choice: Never, _context: &mut Trace) -> Result<Target<Self>, Never> {
        match choice {}
    }
}
