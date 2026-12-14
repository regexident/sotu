//! The awaitable grandchild machine.
//!
//! The machine has the behaviors of the blocking grandchild of the blocking
//! fixture, and it shares its types. Each behavior writes its trace entry as the
//! blocking behavior does, and then suspends once.

use sotu::awaitable::Behavior;
use sotu::prelude::*;
use sotu::{StateKind, StateNode};

use crate::Log;
use crate::pending::suspend;

pub use crate::inner::{Error, Point, State};

#[derive(Default, Debug)]
pub struct Inner;

impl Machine for Inner {
    type State = State;
    type CompositeState = Never;
    type Choice = Never;
    type SubmachineEntry = Never;
    type History = ();
    type Event = Never;
    type Context<'ctx, 'data: 'ctx> = Log;
    type Effect = &'static str;
    type Error = Error;
    type EntryPoint = Point;
    type ExitPoint = Never;

    fn initial() -> Target<Self> {
        Target::state(State::Home).with("inner.initial")
    }

    fn entry_point(entry_point: Point) -> Target<Self> {
        match entry_point {
            Point::Away => Target::state(State::Away).with("inner.point"),
            Point::Broken => Target::state(State::Away).with("inner.broken"),
        }
    }

    fn choice_parent(choice: &Never) -> Option<Never> {
        match *choice {}
    }
}

impl StateNode<Inner> for State {
    fn parent(&self) -> Option<Never> {
        None
    }

    fn kind(&self) -> StateKind {
        StateKind::Simple
    }
}

impl Behavior for Inner {
    async fn state_event<'ctx, 'data: 'ctx>(
        &mut self,
        _state: &mut State,
        event: &Never,
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, Error> {
        match *event {}
    }

    async fn composite_event<'ctx, 'data: 'ctx>(
        &mut self,
        composite: Never,
        _event: &Never,
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, Error> {
        match composite {}
    }

    async fn state_entry<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut State,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        match state {
            State::Home => context.push("home.entry"),
            State::Away => context.push("away.entry"),
        }

        suspend().await;

        Ok(())
    }

    async fn effect<'ctx, 'data: 'ctx>(
        &mut self,
        effect: &'static str,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        context.push(effect);
        suspend().await;

        match effect {
            "inner.broken" => Err(Error::Effect),
            _ => Ok(()),
        }
    }

    async fn choice<'ctx, 'data: 'ctx>(
        &mut self,
        choice: Never,
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Target<Self>, Error> {
        match choice {}
    }
}
