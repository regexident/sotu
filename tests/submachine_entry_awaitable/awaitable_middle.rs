//! The awaitable child of the submachine state in the parent fixture.
//!
//! The child has the hierarchy and the behaviors of the blocking child of the
//! blocking fixture, and it shares its types. Each behavior writes its trace
//! entry as the blocking behavior does, and then suspends once.

use sotu::awaitable::Behavior;
use sotu::prelude::*;
use sotu::{CompositeNode, HistoryKind, HistoryStore, StateKind, StateNode};

use crate::Log;
use crate::pending::suspend;

pub use crate::blocking_middle::{Choice, Composite, History, Point, State};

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
    async fn state_event<'ctx, 'data: 'ctx>(
        &mut self,
        _state: &mut State,
        event: &Never,
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, Never> {
        match *event {}
    }

    async fn composite_event<'ctx, 'data: 'ctx>(
        &mut self,
        _composite: Composite,
        event: &Never,
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, Never> {
        match *event {}
    }

    async fn state_entry<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut State,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Never> {
        match state {
            State::Core => context.push("core.entry"),
            State::Edge => context.push("edge.entry"),
        }

        suspend().await;

        Ok(())
    }

    async fn composite_entry<'ctx, 'data: 'ctx>(
        &mut self,
        _composite: Composite,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Never> {
        context.push("shell.entry");
        suspend().await;

        Ok(())
    }

    async fn state_exit<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut State,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Never> {
        match state {
            State::Core => context.push("core.exit"),
            State::Edge => context.push("edge.exit"),
        }

        suspend().await;

        Ok(())
    }

    async fn composite_exit<'ctx, 'data: 'ctx>(
        &mut self,
        _composite: Composite,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Never> {
        context.push("shell.exit");
        suspend().await;

        Ok(())
    }

    async fn effect<'ctx, 'data: 'ctx>(
        &mut self,
        effect: &'static str,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Never> {
        context.push(effect);
        suspend().await;

        Ok(())
    }

    async fn choice<'ctx, 'data: 'ctx>(
        &mut self,
        choice: Choice,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Target<Self>, Never> {
        match choice {
            Choice::Route => {
                context.push("route.choice");
                suspend().await;

                Ok(Target::state(State::Edge).with("route.edge"))
            }
        }
    }
}
