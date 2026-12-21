//! The child machine of the submachine state in the parent fixture.
//!
//! ```plain
//! initial: Shell, effect "middle.initial"
//!
//! Shell (shallow history, default: Core with effect "shell.default",
//!        initial: Core with effect "shell.initial")
//!   Core
//!   Edge
//! ```
//!
//! The machine has no event.

use sotu::blocking::Behavior;
use sotu::prelude::*;
use sotu::{CompositeNode, HistoryKind, HistoryStore, StateKind, StateNode};

use crate::Log;

/// The entry points of the machine.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Point {
    /// Goes to `Core` in `Shell`.
    Core,
    /// Goes to `Edge` in `Shell`.
    Edge,
    /// Goes to `Shell` itself.
    Shell,
    /// Goes to the history of `Shell`.
    Recall,
    /// Goes to the choice `Route`, which selects `Edge`.
    Route,
    /// Returns the initial target of the machine.
    Initial,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum State {
    Core,
    Edge,
}

/// The choice pseudostates of the machine. `Route` is in the top region.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Choice {
    Route,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Composite {
    Shell,
}

/// The history of the child: the slot of `Shell`.
#[derive(Default, Debug)]
pub struct History {
    pub shell: Option<State>,
}

#[derive(Default, Debug)]
pub struct Middle;

impl Machine for Middle {
    type State = State;
    type CompositeState = Composite;
    type Choice = Choice;
    type SubmachineEntry = Never;
    type History = History;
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
            Point::Edge => Target::state(State::Edge).with("point.edge"),
            Point::Shell => Target::composite(Composite::Shell).with("point.shell"),
            Point::Recall => Target::history(Composite::Shell).with("point.recall"),
            Point::Route => Target::choice(Choice::Route).with("point.route"),
            Point::Initial => Self::initial(),
        }
    }

    fn choice_parent(choice: &Choice) -> Option<Composite> {
        match choice {
            Choice::Route => None,
        }
    }
}

impl StateNode<Middle> for State {
    fn parent(&self) -> Option<Composite> {
        match self {
            Self::Core | Self::Edge => Some(Composite::Shell),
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
        Some(HistoryKind::Shallow)
    }

    fn history_default(self) -> Option<Target<Middle>> {
        Some(Target::state(State::Core).with("shell.default"))
    }
}

impl HistoryStore<Middle> for History {
    fn record(&mut self, _composite: Composite, state: &State) {
        self.shell = Some(*state);
    }

    fn take(&mut self, _composite: Composite) -> Option<State> {
        self.shell.take()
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
            State::Edge => context.push("edge.entry"),
        }

        Ok(())
    }

    fn composite_entry(&mut self, _composite: Composite, context: &mut Log) -> Result<(), Never> {
        context.push("shell.entry");

        Ok(())
    }

    fn state_exit(&mut self, state: &mut State, context: &mut Log) -> Result<(), Never> {
        match state {
            State::Core => context.push("core.exit"),
            State::Edge => context.push("edge.exit"),
        }

        Ok(())
    }

    fn composite_exit(&mut self, _composite: Composite, context: &mut Log) -> Result<(), Never> {
        context.push("shell.exit");

        Ok(())
    }

    fn effect(&mut self, effect: &'static str, context: &mut Log) -> Result<(), Never> {
        context.push(effect);

        Ok(())
    }

    fn choice(&mut self, choice: Choice, context: &mut Log) -> Result<Target<Self>, Never> {
        match choice {
            Choice::Route => {
                context.push("route.choice");

                Ok(Target::state(State::Edge).with("route.edge"))
            }
        }
    }
}
