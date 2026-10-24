//! The innermost machine of the nested fixture: one state `Run`.

use sotu::blocking::Behavior;
use sotu::prelude::*;
use sotu::{StateKind, StateNode};

use super::Log;

#[derive(Debug)]
pub enum Input {
    Ping,
    Stop,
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
    type Error = Never;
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
    fn state_event(
        &mut self,
        _state: &mut State,
        event: &Input,
        context: &mut Log,
    ) -> Result<Outcome<Self>, Never> {
        context.push("run.event");

        Ok(match event {
            Input::Ping => Handled,
            Input::Stop => Transition(Target::terminate().with("inner.stop")),
        })
    }

    fn composite_event(
        &mut self,
        composite: Never,
        _event: &Input,
        _context: &mut Log,
    ) -> Result<Outcome<Self>, Never> {
        match composite {}
    }

    fn state_entry(&mut self, _state: &mut State, context: &mut Log) -> Result<(), Never> {
        context.push("run.entry");

        Ok(())
    }

    fn state_exit(&mut self, _state: &mut State, context: &mut Log) -> Result<(), Never> {
        context.push("run.exit");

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
