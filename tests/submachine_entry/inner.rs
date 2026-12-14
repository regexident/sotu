//! The grandchild machine: the child of the submachine state of the child.
//!
//! ```plain
//! initial: Home, effect "inner.initial"
//!
//! Home
//! Away
//! ```
//!
//! The machine has no event.

use sotu::blocking::Behavior;
use sotu::prelude::*;
use sotu::{StateKind, StateNode};

use crate::Log;

/// The entry points of the machine.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Point {
    /// Goes to `Away`, with the effect "inner.point".
    Away,
    /// Goes to `Away`, with an effect that fails.
    Broken,
}

/// The error type of the machine. It differs from the error type of its
/// parent.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Error {
    Effect,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum State {
    Home,
    Away,
}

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
    fn state_event(
        &mut self,
        _state: &mut State,
        event: &Never,
        _context: &mut Log,
    ) -> Result<Outcome<Self>, Error> {
        match *event {}
    }

    fn composite_event(
        &mut self,
        composite: Never,
        _event: &Never,
        _context: &mut Log,
    ) -> Result<Outcome<Self>, Error> {
        match composite {}
    }

    fn state_entry(&mut self, state: &mut State, context: &mut Log) -> Result<(), Error> {
        match state {
            State::Home => context.push("home.entry"),
            State::Away => context.push("away.entry"),
        }

        Ok(())
    }

    fn effect(&mut self, effect: &'static str, context: &mut Log) -> Result<(), Error> {
        context.push(effect);

        match effect {
            "inner.broken" => Err(Error::Effect),
            _ => Ok(()),
        }
    }

    fn choice(&mut self, choice: Never, _context: &mut Log) -> Result<Target<Self>, Error> {
        match choice {}
    }
}
