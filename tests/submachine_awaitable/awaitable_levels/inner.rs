//! The innermost machine of the nested fixture: the state `Run`, and the states
//! `Side` and `Idle` for the scenarios of failures.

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
    /// `Run` goes to `Side` with an effect that fails.
    Break,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Error {
    Handler,
    Effect,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum State {
    Run,
    Side,
    Idle,
}

/// The data of the innermost machine.
#[derive(Default, Debug)]
pub struct Inner {
    /// The machine has a recovery function that enters `Idle`.
    pub recoverable: bool,
    /// The error that the recovery function received.
    pub seen: Option<Error>,
}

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
        state: &mut State,
        event: &Input,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, Error> {
        match state {
            State::Run => context.push("run.event"),
            State::Side => context.push("side.event"),
            State::Idle => context.push("idle.event"),
        }

        suspend().await;

        if *state != State::Run {
            return Ok(Unhandled);
        }

        Ok(match event {
            Input::Ping => Handled,
            Input::Stop => Transition(Target::terminate().with("inner.stop")),
            Input::Boom => return Err(Error::Handler),
            Input::Break => Transition(Target::state(State::Side).with("fail")),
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
        state: &mut State,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        context.push(match state {
            State::Run => "run.entry",
            State::Side => "side.entry",
            State::Idle => "idle.entry",
        });
        suspend().await;

        Ok(())
    }

    async fn state_exit<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut State,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        context.push(match state {
            State::Run => "run.exit",
            State::Side => "side.exit",
            State::Idle => "idle.exit",
        });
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
            "fail" => Err(Error::Effect),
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

    async fn recovery<'ctx, 'data: 'ctx>(
        &mut self,
        error: &Error,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Option<Target<Self>> {
        if !self.recoverable {
            return None;
        }

        context.push("inner.recovery");
        suspend().await;
        self.seen = Some(*error);

        Some(Target::state(State::Idle))
    }
}
