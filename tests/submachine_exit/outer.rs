//! The root machine of the nested fixture.
//!
//! ```plain
//! initial: Shell
//!
//! Shell
//!   Slot (submachine state of Top)
//! Harbor
//! ```
//!
//! The continuation of `Slot` maps the exit point `Out` of `Top` to `Harbor` and
//! the exit point `Down` to the terminate pseudostate. Each of the three machines
//! has its own error type.

use sotu::blocking::Behavior;
use sotu::prelude::*;
use sotu::submachine::blocking::{self, Binding};
use sotu::submachine::{DispatchFailure, Dispatched, EnterFailure, Entered, Entrance};
use sotu::{CompositeNode, HistoryKind, StateKind, StateNode, Submachine};

use crate::Log;
use crate::leaver::Same;
use crate::top::{self, Event, Top};

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Error {
    Top(top::Error),
    /// The exit behavior of `Slot` failed.
    SlotExit,
}

/// The behavior of the machine that fails.
#[derive(Default, Copy, Clone, Eq, PartialEq, Debug)]
pub enum Fault {
    #[default]
    None,
    /// The exit behavior of `Slot` returns [`Error::SlotExit`].
    SlotExit,
}

impl From<top::Error> for Error {
    fn from(error: top::Error) -> Self {
        Self::Top(error)
    }
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum State {
    Slot,
    Harbor,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Composite {
    Shell,
}

#[derive(Default, Debug)]
pub struct Outer {
    pub top: Submachine<Top>,
    pub fault: Fault,
    /// If `true`, the recovery function names `Harbor` as the target.
    pub recovers: bool,
}

impl Machine for Outer {
    type State = State;
    type CompositeState = Composite;
    type Choice = Never;
    type SubmachineEntry = Never;
    type History = ();
    type Event = Event;
    type Context<'ctx, 'data: 'ctx> = Log;
    type Effect = &'static str;
    type Error = Error;
    type EntryPoint = Never;
    type ExitPoint = Never;

    fn initial() -> Target<Self> {
        Target::composite(Composite::Shell)
    }

    fn entry_point(entry_point: Never) -> Target<Self> {
        match entry_point {}
    }

    fn choice_parent(choice: &Never) -> Option<Composite> {
        match *choice {}
    }

    fn submachine_parent(entry: &Never) -> Option<Composite> {
        match *entry {}
    }

    fn discard_submachine(&mut self, state: &State) {
        if state == &State::Slot {
            Submachine::discard(&mut self.top);
        }
    }

    fn reset_submachines(&mut self) {
        Submachine::reset(&mut self.top);
    }
}

impl StateNode<Outer> for State {
    fn parent(&self) -> Option<Composite> {
        match self {
            Self::Slot => Some(Composite::Shell),
            Self::Harbor => None,
        }
    }

    fn kind(&self) -> StateKind {
        match self {
            Self::Slot => StateKind::Submachine,
            Self::Harbor => StateKind::Simple,
        }
    }
}

impl CompositeNode<Outer> for Composite {
    fn parent(self) -> Option<Self> {
        None
    }

    fn initial(self) -> Target<Outer> {
        Target::state(State::Slot)
    }

    fn history(self) -> Option<HistoryKind> {
        None
    }

    fn history_default(self) -> Option<Target<Outer>> {
        None
    }
}

pub struct Slot;

impl Binding<Outer> for Slot {
    type Child = Top;
    type Events = Same;

    fn submachine(parent: &Outer) -> &Submachine<Top> {
        &parent.top
    }

    fn submachine_mut(parent: &mut Outer) -> &mut Submachine<Top> {
        &mut parent.top
    }

    fn context<'a, 'ctx, 'data: 'ctx>(context: &'a mut Log) -> &'a mut Log {
        context
    }

    fn exit_point(exit_point: top::Exit) -> Target<Outer> {
        match exit_point {
            top::Exit::Out => Target::state(State::Harbor).with("outer.landing"),
            top::Exit::Down => Target::terminate().with("outer.terminate"),
        }
    }

    fn entry(_parent: &mut Outer, context: &mut Log) -> Result<(), Error> {
        context.push("slot.entry");

        Ok(())
    }

    fn exit(parent: &mut Outer, context: &mut Log) -> Result<(), Error> {
        context.push("slot.exit");

        match parent.fault {
            Fault::SlotExit => Err(Error::SlotExit),
            Fault::None => Ok(()),
        }
    }
}

impl Behavior for Outer {
    fn state_event(
        &mut self,
        state: &mut State,
        _event: &Event,
        context: &mut Log,
    ) -> Result<Outcome<Self>, Error> {
        Ok(match state {
            State::Slot => {
                context.push("slot.event");

                Unhandled
            }
            State::Harbor => Unhandled,
        })
    }

    fn state_entry(&mut self, state: &mut State, context: &mut Log) -> Result<(), Error> {
        if matches!(state, State::Harbor) {
            context.push("harbor.entry");
        }

        Ok(())
    }

    fn composite_event(
        &mut self,
        _composite: Composite,
        _event: &Event,
        _context: &mut Log,
    ) -> Result<Outcome<Self>, Error> {
        Ok(Unhandled)
    }

    fn composite_entry(&mut self, _composite: Composite, context: &mut Log) -> Result<(), Error> {
        context.push("shell.entry");

        Ok(())
    }

    fn composite_exit(&mut self, _composite: Composite, context: &mut Log) -> Result<(), Error> {
        context.push("shell.exit");

        Ok(())
    }

    fn effect(&mut self, effect: &'static str, context: &mut Log) -> Result<(), Error> {
        context.push(effect);

        Ok(())
    }

    fn recovery(&mut self, _error: &Error, _context: &mut Log) -> Option<Target<Self>> {
        self.recovers.then(|| Target::state(State::Harbor))
    }

    fn choice(&mut self, choice: Never, _context: &mut Log) -> Result<Target<Self>, Error> {
        match choice {}
    }

    fn submachine_dispatch(
        &mut self,
        state: &State,
        event: Event,
        context: &mut Log,
    ) -> Result<Dispatched<Self>, DispatchFailure<Self>> {
        match state {
            State::Slot => blocking::dispatch::<Slot, _>(self, event, context),
            State::Harbor => Ok(Dispatched::Unhandled(event)),
        }
    }

    fn submachine_enter(
        &mut self,
        entrance: Entrance<Self>,
        context: &mut Log,
    ) -> Result<Entered<Self>, EnterFailure<Self>> {
        match entrance {
            Entrance::State(State::Slot) => {
                blocking::enter::<Slot, _>(self, State::Slot, None, context)
            }
            Entrance::Entry(entry) => match entry {},
            Entrance::State(state @ State::Harbor) => Ok(Entered::State(state)),
        }
    }

    fn submachine_exit(&mut self, state: &State, context: &mut Log) -> Result<(), Error> {
        match state {
            State::Slot => blocking::exit::<Slot, _>(self, context),
            State::Harbor => Ok(()),
        }
    }

    fn submachine_completed(&self, _state: &State) -> bool {
        false
    }
}
