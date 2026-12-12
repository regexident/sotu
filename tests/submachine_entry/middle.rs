//! The child machine of the submachine state in the parent fixture.
//!
//! ```plain
//! initial: Shell, effect "middle.initial"
//!
//! Shell (entry "shell.entry", initial: Core with effect "shell.initial")
//!   Core
//! ```
//!
//! The machine has no event.

use sotu::blocking::Behavior;
use sotu::prelude::*;
use sotu::{CompositeNode, HistoryKind, StateKind, StateNode};

use crate::Log;

/// The entry points of the machine.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Point {
    /// Goes to `Core` in `Shell`.
    Core,
    /// Goes to `Shell` itself.
    Shell,
    /// Returns the initial target of the machine.
    Initial,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum State {
    Core,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Composite {
    Shell,
}

#[derive(Default, Debug)]
pub struct Middle;

impl Machine for Middle {
    type State = State;
    type CompositeState = Composite;
    type Choice = Never;
    type SubmachineEntry = Never;
    type History = ();
    type Event = Never;
    type Context<'ctx, 'data: 'ctx> = Log;
    type Effect = &'static str;
    type Error = Never;
    type EntryPoint = Point;
    type ExitPoint = Never;

    fn initial() -> Target<Self> {
        Target::composite(Composite::Shell).with("middle.initial")
    }

    fn entry_point(entry_point: Point) -> Target<Self> {
        match entry_point {
            Point::Core => Target::state(State::Core).with("point.core"),
            Point::Shell => Target::composite(Composite::Shell).with("point.shell"),
            Point::Initial => Self::initial(),
        }
    }

    fn choice_parent(choice: &Never) -> Option<Composite> {
        match *choice {}
    }
}

impl StateNode<Middle> for State {
    fn parent(&self) -> Option<Composite> {
        match self {
            Self::Core => Some(Composite::Shell),
        }
    }

    fn kind(&self) -> StateKind {
        StateKind::Simple
    }
}

impl CompositeNode<Middle> for Composite {
    fn parent(self) -> Option<Self> {
        None
    }

    fn initial(self) -> Target<Middle> {
        Target::state(State::Core).with("shell.initial")
    }

    fn history(self) -> Option<HistoryKind> {
        None
    }

    fn history_default(self) -> Option<Target<Middle>> {
        None
    }
}

impl Behavior for Middle {
    fn state_event(
        &mut self,
        _state: &mut State,
        event: &Never,
        _context: &mut Log,
    ) -> Result<Outcome<Self>, Never> {
        match *event {}
    }

    fn composite_event(
        &mut self,
        _composite: Composite,
        event: &Never,
        _context: &mut Log,
    ) -> Result<Outcome<Self>, Never> {
        match *event {}
    }

    fn state_entry(&mut self, state: &mut State, context: &mut Log) -> Result<(), Never> {
        match state {
            State::Core => context.push("core.entry"),
        }

        Ok(())
    }

    fn composite_entry(&mut self, _composite: Composite, context: &mut Log) -> Result<(), Never> {
        context.push("shell.entry");

        Ok(())
    }

    fn effect(&mut self, effect: &'static str, context: &mut Log) -> Result<(), Never> {
        context.push(effect);

        Ok(())
    }

    fn choice(&mut self, choice: Never, _context: &mut Log) -> Result<Target<Self>, Never> {
        match choice {}
    }
}
