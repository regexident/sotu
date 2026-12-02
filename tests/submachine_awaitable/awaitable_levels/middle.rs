//! The middle machine of the nested fixture: one submachine state of `Inner`.

use sotu::awaitable::Behavior;
use sotu::prelude::*;
use sotu::submachine::awaitable;
use sotu::submachine::awaitable::Binding;
use sotu::submachine::{DispatchFailure, Dispatched, EnterFailure, Entered, Entrance};
use sotu::{Probe, StateKind, StateNode, SubEvent};

use super::{Log, inner};
use crate::pending::suspend;

#[derive(Eq, PartialEq, Debug)]
pub enum Input {
    Down(inner::Input),
    Own,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Error {
    Inner(inner::Error),
}

impl From<inner::Error> for Error {
    fn from(error: inner::Error) -> Self {
        Self::Inner(error)
    }
}

impl SubEvent<Input> for inner::Input {
    fn project(event: Input) -> Result<Self, Input> {
        match event {
            Input::Down(event) => Ok(event),
            event @ Input::Own => Err(event),
        }
    }

    fn embed(self) -> Input {
        Input::Down(self)
    }
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum State {
    Nested(Option<inner::State>),
}

#[derive(Default)]
pub struct Middle {
    pub inner: inner::Inner,
}

pub struct Nested;

impl Binding<Middle> for Nested {
    type Child = inner::Inner;
    type Events = Probe;

    fn machine(parent: &mut Middle) -> &mut inner::Inner {
        &mut parent.inner
    }

    fn history(history: &mut ()) -> &mut () {
        history
    }

    fn context<'a, 'ctx, 'data: 'ctx>(context: &'a mut Log) -> &'a mut Log {
        context
    }

    fn state(leaf: inner::State) -> State {
        State::Nested(Some(leaf))
    }

    fn leaf(state: State) -> Option<inner::State> {
        let State::Nested(leaf) = state;

        leaf
    }

    async fn entry<'ctx, 'data: 'ctx>(
        _parent: &mut Middle,
        context: &mut <Middle as Machine>::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        context.push("nested.entry");
        suspend().await;

        Ok(())
    }

    async fn exit<'ctx, 'data: 'ctx>(
        _parent: &mut Middle,
        context: &mut <Middle as Machine>::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        context.push("nested.exit");
        suspend().await;

        Ok(())
    }
}

impl Machine for Middle {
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
        Target::state(State::Nested(None))
    }

    fn entry_point(entry_point: Never) -> Target<Self> {
        match entry_point {}
    }

    fn choice_parent(choice: &Never) -> Option<Never> {
        match *choice {}
    }
}

impl StateNode<Middle> for State {
    fn parent(&self) -> Option<Never> {
        None
    }

    fn kind(&self) -> StateKind {
        StateKind::Submachine
    }
}

impl Behavior for Middle {
    async fn state_event<'ctx, 'data: 'ctx>(
        &mut self,
        _state: &mut State,
        event: &Input,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, Error> {
        context.push("middle.event");
        suspend().await;

        Ok(match event {
            Input::Own => Handled,
            Input::Down(_) => Unhandled,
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

    async fn submachine_dispatch<'ctx, 'data: 'ctx>(
        &mut self,
        leaf: &mut Option<State>,
        history: &mut (),
        event: Input,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Dispatched<Self>, DispatchFailure<Self>> {
        awaitable::dispatch::<Nested, _, _>(self, leaf, history, event, context).await
    }

    async fn submachine_enter<'ctx, 'data: 'ctx>(
        &mut self,
        _entrance: Entrance<Self>,
        history: &mut (),
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Entered<Self>, EnterFailure<Self>> {
        awaitable::enter::<Nested, _, _>(self, history, context).await
    }

    async fn submachine_exit<'ctx, 'data: 'ctx>(
        &mut self,
        leaf: &mut Option<State>,
        history: &mut (),
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        awaitable::exit::<Nested, _, _>(self, leaf, history, context).await
    }

    fn submachine_completed(&self, state: &State) -> bool {
        let State::Nested(leaf) = state;

        leaf.as_ref()
            .is_some_and(awaitable::completed::<Nested, Self>)
    }
}
