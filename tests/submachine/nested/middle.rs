//! The middle machine of the nested fixture: one submachine state of `Inner`.

use sotu::blocking::Behavior;
use sotu::prelude::*;
use sotu::submachine::blocking::{self, Binding};
use sotu::submachine::{DispatchFailure, Dispatched, EnterFailure, Entered, Entrance};
use sotu::{Probe, StateKind, StateNode, SubEvent};

use super::{Log, inner};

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

    fn entry(_parent: &mut Middle, context: &mut Log) -> Result<(), Error> {
        context.push("nested.entry");

        Ok(())
    }

    fn exit(_parent: &mut Middle, context: &mut Log) -> Result<(), Error> {
        context.push("nested.exit");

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
    fn state_event(
        &mut self,
        _state: &mut State,
        event: &Input,
        context: &mut Log,
    ) -> Result<Outcome<Self>, Error> {
        context.push("middle.event");

        Ok(match event {
            Input::Own => Handled,
            Input::Down(_) => Unhandled,
        })
    }

    fn composite_event(
        &mut self,
        composite: Never,
        _event: &Input,
        _context: &mut Log,
    ) -> Result<Outcome<Self>, Error> {
        match composite {}
    }

    fn effect(&mut self, effect: &'static str, context: &mut Log) -> Result<(), Error> {
        context.push(effect);

        Ok(())
    }

    fn choice(&mut self, choice: Never, _context: &mut Log) -> Result<Target<Self>, Error> {
        match choice {}
    }

    fn submachine_dispatch(
        &mut self,
        leaf: &mut Option<State>,
        history: &mut (),
        event: Input,
        context: &mut Log,
    ) -> Result<Dispatched<Self>, DispatchFailure<Self>> {
        blocking::dispatch::<Nested, _>(self, leaf, history, event, context)
    }

    fn submachine_enter(
        &mut self,
        _entrance: Entrance<Self>,
        history: &mut (),
        context: &mut Log,
    ) -> Result<Entered<Self>, EnterFailure<Self>> {
        blocking::enter::<Nested, _>(self, history, context)
    }

    fn submachine_exit(
        &mut self,
        leaf: &mut Option<State>,
        history: &mut (),
        context: &mut Log,
    ) -> Result<(), Error> {
        blocking::exit::<Nested, _>(self, leaf, history, context)
    }

    fn submachine_completed(&self, state: &State) -> bool {
        let State::Nested(leaf) = state;

        leaf.as_ref()
            .is_some_and(blocking::completed::<Nested, Self>)
    }
}
