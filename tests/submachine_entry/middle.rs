//! The child machine of the submachine state in the parent fixture.
//!
//! ```plain
//! initial: Shell, effect "middle.initial"
//!
//! Shell (shallow history, default: Core with effect "shell.default",
//!        initial: Core with effect "shell.initial")
//!   Core
//!   Edge
//! Slot (submachine state of Inner)
//! Done (final)
//! ```
//!
//! The machine has no event.

use sotu::blocking::Behavior;
use sotu::prelude::*;
use sotu::submachine::blocking::{self, Binding};
use sotu::submachine::{DispatchFailure, Dispatched, EnterFailure, Entered, Entrance};
use sotu::{CompositeNode, EventMap, HistoryKind, HistoryStore, StateKind, StateNode, Submachine};

use crate::{Log, inner};

/// The entry points of the machine.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Point {
    /// Goes to `Core` in `Shell`.
    Core,
    /// Goes to `Edge` in `Shell`.
    Edge,
    /// Goes to `Shell` itself.
    Shell,
    /// Goes to the history of `Shell`.
    Recall,
    /// Goes to the choice `Route`, which selects `Edge`.
    Route,
    /// Goes to `Slot` through the entry point `Away` of its child.
    Inner,
    /// Goes to `Slot` through the entry point `Broken` of its child.
    InnerBroken,
    /// Goes to `Core`, with an effect that fails.
    Fail,
    /// Goes to the final state `Done`.
    Finish,
    /// Goes to the terminate pseudostate.
    Stop,
    /// Returns the initial target of the machine.
    Initial,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum State {
    Core,
    Edge,
    Slot(Option<inner::State>),
    Done,
}

/// The target of `Target::submachine`: `Slot` through an entry point.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Entry {
    Slot(Option<inner::Point>),
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Error {
    Effect,
    Completion,
    Inner(inner::Error),
}

impl From<inner::Error> for Error {
    fn from(error: inner::Error) -> Self {
        Self::Inner(error)
    }
}

/// The map of `Slot`. The machines have no event.
pub struct Silent;

impl EventMap<Never, Never> for Silent {
    fn project(event: Never) -> Result<Never, Never> {
        match event {}
    }

    fn embed(event: Never) -> Never {
        match event {}
    }
}

/// The choice pseudostates of the machine. `Route` is in the top region.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Choice {
    Route,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Composite {
    Shell,
}

/// The history of the child: the slot of `Shell`.
#[derive(Default, Debug)]
pub struct History {
    pub shell: Option<State>,
}

#[derive(Default, Debug)]
pub struct Middle {
    pub inner: Submachine<inner::Inner>,
    /// The completion function of `Core` fails.
    pub fail_completion: bool,
    /// The machine has a recovery function that enters `Done`.
    pub recoverable: bool,
}

impl Machine for Middle {
    type State = State;
    type CompositeState = Composite;
    type Choice = Choice;
    type SubmachineEntry = Entry;
    type History = History;
    type Event = Never;
    type Context<'ctx, 'data: 'ctx> = Log;
    type Effect = &'static str;
    type Error = Error;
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
            Point::Inner => {
                Target::submachine(Entry::Slot(Some(inner::Point::Away))).with("point.inner")
            }
            Point::InnerBroken => Target::submachine(Entry::Slot(Some(inner::Point::Broken)))
                .with("point.inner_broken"),
            Point::Fail => Target::state(State::Core).with("point.fail"),
            Point::Finish => Target::state(State::Done).with("point.finish"),
            Point::Stop => Target::terminate().with("point.stop"),
            Point::Initial => Self::initial(),
        }
    }

    fn choice_parent(choice: &Choice) -> Option<Composite> {
        match choice {
            Choice::Route => None,
        }
    }

    fn discard_submachine(&mut self, state: &State) {
        if matches!(state, State::Slot(_)) {
            Submachine::discard(&mut self.inner);
        }
    }

    fn reset_submachines(&mut self) {
        Submachine::reset(&mut self.inner);
    }
}

impl StateNode<Middle> for State {
    fn parent(&self) -> Option<Composite> {
        match self {
            Self::Core | Self::Edge => Some(Composite::Shell),
            Self::Slot(_) | Self::Done => None,
        }
    }

    fn kind(&self) -> StateKind {
        match self {
            Self::Core | Self::Edge => StateKind::Simple,
            Self::Slot(_) => StateKind::Submachine,
            Self::Done => StateKind::Final,
        }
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
        _composite: Composite,
        event: &Never,
        _context: &mut Log,
    ) -> Result<Outcome<Self>, Error> {
        match *event {}
    }

    fn state_entry(&mut self, state: &mut State, context: &mut Log) -> Result<(), Error> {
        match state {
            State::Core => context.push("core.entry"),
            State::Edge => context.push("edge.entry"),
            State::Slot(_) | State::Done => {}
        }

        Ok(())
    }

    fn composite_entry(&mut self, _composite: Composite, context: &mut Log) -> Result<(), Error> {
        context.push("shell.entry");

        Ok(())
    }

    fn state_exit(&mut self, state: &mut State, context: &mut Log) -> Result<(), Error> {
        match state {
            State::Core => context.push("core.exit"),
            State::Edge => context.push("edge.exit"),
            State::Slot(_) | State::Done => {}
        }

        Ok(())
    }

    fn composite_exit(&mut self, _composite: Composite, context: &mut Log) -> Result<(), Error> {
        context.push("shell.exit");

        Ok(())
    }

    fn state_completion(
        &mut self,
        state: &mut State,
        context: &mut Log,
    ) -> Result<Outcome<Self>, Error> {
        if self.fail_completion && *state == State::Core {
            context.push("core.completion");

            return Err(Error::Completion);
        }

        Ok(Unhandled)
    }

    fn effect(&mut self, effect: &'static str, context: &mut Log) -> Result<(), Error> {
        context.push(effect);

        match effect {
            "point.fail" => Err(Error::Effect),
            _ => Ok(()),
        }
    }

    fn recovery(&mut self, _error: &Error, context: &mut Log) -> Option<Target<Self>> {
        if !self.recoverable {
            return None;
        }

        context.push("middle.recovery");

        Some(Target::state(State::Done))
    }

    fn choice(&mut self, choice: Choice, context: &mut Log) -> Result<Target<Self>, Error> {
        match choice {
            Choice::Route => {
                context.push("route.choice");

                Ok(Target::state(State::Edge).with("route.edge"))
            }
        }
    }

    fn submachine_dispatch(
        &mut self,
        leaf: &mut Option<State>,
        history: &mut History,
        event: Never,
        context: &mut Log,
    ) -> Result<Dispatched<Self>, DispatchFailure<Self>> {
        match leaf {
            Some(State::Slot(_)) => {
                blocking::dispatch::<Slot, _>(self, leaf, history, event, context)
            }
            Some(State::Core | State::Edge | State::Done) | None => {
                Ok(Dispatched::Unhandled(event))
            }
        }
    }

    fn submachine_enter(
        &mut self,
        entrance: Entrance<Self>,
        history: &mut History,
        context: &mut Log,
    ) -> Result<Entered<Self>, EnterFailure<Self>> {
        match entrance {
            Entrance::State(State::Slot(_)) => {
                blocking::enter::<Slot, _>(self, None, history, context)
            }
            Entrance::Entry(Entry::Slot(entry_point)) => {
                blocking::enter::<Slot, _>(self, entry_point, history, context)
            }
            Entrance::State(state @ (State::Core | State::Edge | State::Done)) => {
                Ok(Entered::State(state))
            }
        }
    }

    fn submachine_exit(
        &mut self,
        leaf: &mut Option<State>,
        history: &mut History,
        context: &mut Log,
    ) -> Result<(), Error> {
        match leaf {
            Some(State::Slot(_)) => blocking::exit::<Slot, _>(self, leaf, history, context),
            Some(State::Core | State::Edge | State::Done) | None => Ok(()),
        }
    }

    fn submachine_completed(&self, state: &State) -> bool {
        match state {
            State::Slot(leaf) => leaf.as_ref().is_some_and(blocking::completed::<Slot, Self>),
            State::Core | State::Edge | State::Done => false,
        }
    }
}

pub struct Slot;

impl Binding<Middle> for Slot {
    type Child = inner::Inner;
    type Events = Silent;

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
        State::Slot(Some(leaf))
    }

    fn leaf(state: State) -> Option<inner::State> {
        match state {
            State::Slot(leaf) => leaf,
            State::Core | State::Edge | State::Done => None,
        }
    }

    fn entry(_parent: &mut Middle, context: &mut Log) -> Result<(), Error> {
        context.push("slot.entry");

        Ok(())
    }

    fn exit(_parent: &mut Middle, context: &mut Log) -> Result<(), Error> {
        context.push("slot.exit");

        Ok(())
    }
}
