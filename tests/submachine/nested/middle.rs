//! The middle machine of the nested fixture: one submachine state of `Inner`,
//! and the state `Resting` for the scenarios of failures.

use sotu::blocking::Behavior;
use sotu::prelude::*;
use sotu::submachine::blocking::{self, Binding};
use sotu::submachine::{DispatchFailure, Dispatched, EnterFailure, Entered, Entrance};
use sotu::{Probe, StateKind, StateNode, SubEvent, Submachine};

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
    Resting,
}

/// The data of the middle machine. It owns the machine of its submachine state.
#[derive(Default, Debug)]
pub struct Middle {
    pub inner: Submachine<inner::Inner>,
    /// The machine has a recovery function that enters `Resting`.
    pub recoverable: bool,
    /// The error that the recovery function received.
    pub seen: Option<Error>,
}

pub struct Nested;

impl Binding<Middle> for Nested {
    type Child = inner::Inner;
    type Events = Probe;

    fn submachine(parent: &Middle) -> &Submachine<inner::Inner> {
        &parent.inner
    }

    fn submachine_mut(parent: &mut Middle) -> &mut Submachine<inner::Inner> {
        &mut parent.inner
    }

    fn context<'a, 'ctx, 'data: 'ctx>(context: &'a mut Log) -> &'a mut Log {
        context
    }

    fn state(leaf: inner::State) -> State {
        State::Nested(Some(leaf))
    }

    fn leaf(state: State) -> Option<inner::State> {
        match state {
            State::Nested(leaf) => leaf,
            State::Resting => None,
        }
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

    fn discard_submachine(&mut self, state: &State) {
        if matches!(state, State::Nested(_)) {
            Submachine::discard(&mut self.inner);
        }
    }

    fn reset_submachines(&mut self) {
        Submachine::reset(&mut self.inner);
    }
}

impl StateNode<Middle> for State {
    fn parent(&self) -> Option<Never> {
        None
    }

    fn kind(&self) -> StateKind {
        match self {
            Self::Nested(_) => StateKind::Submachine,
            Self::Resting => StateKind::Simple,
        }
    }
}

impl Behavior for Middle {
    fn state_event(
        &mut self,
        state: &mut State,
        event: &Input,
        context: &mut Log,
    ) -> Result<Outcome<Self>, Error> {
        context.push(match state {
            State::Nested(_) => "middle.event",
            State::Resting => "resting.event",
        });

        Ok(match (state, event) {
            (State::Nested(_), Input::Own) => Handled,
            (State::Nested(_), Input::Down(_)) | (State::Resting, _) => Unhandled,
        })
    }

    fn state_entry(&mut self, state: &mut State, context: &mut Log) -> Result<(), Error> {
        if matches!(state, State::Resting) {
            context.push("resting.entry");
        }

        Ok(())
    }

    fn recovery(&mut self, error: &Error, context: &mut Log) -> Option<Target<Self>> {
        if !self.recoverable {
            return None;
        }

        context.push("middle.recovery");
        self.seen = Some(*error);

        Some(Target::state(State::Resting))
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
        match leaf {
            Some(State::Nested(_)) => {
                blocking::dispatch::<Nested, _>(self, leaf, history, event, context)
            }
            Some(State::Resting) | None => Ok(Dispatched::Unhandled(event)),
        }
    }

    fn submachine_enter(
        &mut self,
        entrance: Entrance<Self>,
        history: &mut (),
        context: &mut Log,
    ) -> Result<Entered<Self>, EnterFailure<Self>> {
        match entrance {
            Entrance::State(State::Nested(_)) => {
                blocking::enter::<Nested, _>(self, None, history, context)
            }
            Entrance::State(state @ State::Resting) => Ok(Entered::State(state)),
        }
    }

    fn submachine_exit(
        &mut self,
        leaf: &mut Option<State>,
        history: &mut (),
        context: &mut Log,
    ) -> Result<(), Error> {
        match leaf {
            Some(State::Nested(_)) => blocking::exit::<Nested, _>(self, leaf, history, context),
            Some(State::Resting) | None => Ok(()),
        }
    }

    fn submachine_completed(&self, state: &State) -> bool {
        match state {
            State::Nested(leaf) => leaf
                .as_ref()
                .is_some_and(blocking::completed::<Nested, Self>),
            State::Resting => false,
        }
    }
}
