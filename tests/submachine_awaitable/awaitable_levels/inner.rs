//! The innermost machine of the nested fixture: one state `Run`.

use sotu::awaitable::Behavior;
use sotu::prelude::*;
use sotu::{StateKind, StateNode};

use super::Log;
use crate::pending::suspend;

#[derive(Eq, PartialEq, Debug)]
pub enum Input {
    Ping,
    Stop,
    /// The handler of `Run` fails.
    Boom,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Error {
    Handler,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum State {
    Run,
}

#[derive(Default)]
pub struct Inner;

impl Machine for Inner {
    type State = State;
    type CompositeState = Never;
    type Choice = Never;
    type SubmachineEntry = Never;
    type History = ();
    type Event = Input;
    type Context<'ctx, 'data: 'ctx> = Log;
    type Effect = &'static str;
    type Error = Error;
    type EntryPoint = Never;
    type ExitPoint = Never;

    fn initial() -> Target<Self> {
        Target::state(State::Run)
    }

    fn entry_point(entry_point: Never) -> Target<Self> {
        match entry_point {}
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
        event: &Input,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, Error> {
        context.push("run.event");
        suspend().await;

        Ok(match event {
            Input::Ping => Handled,
            Input::Stop => Transition(Target::terminate().with("inner.stop")),
            Input::Boom => return Err(Error::Handler),
        })
    }

    async fn composite_event<'ctx, 'data: 'ctx>(
        &mut self,
        composite: Never,
        _event: &Input,
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, Error> {
        match composite {}
    }

    async fn state_entry<'ctx, 'data: 'ctx>(
        &mut self,
        _state: &mut State,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        context.push("run.entry");
        suspend().await;

        Ok(())
    }

    async fn state_exit<'ctx, 'data: 'ctx>(
        &mut self,
        _state: &mut State,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        context.push("run.exit");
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

        Ok(())
    }

    async fn choice<'ctx, 'data: 'ctx>(
        &mut self,
        choice: Never,
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Target<Self>, Error> {
        match choice {}
    }
}
