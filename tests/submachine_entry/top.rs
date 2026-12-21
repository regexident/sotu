//! The parent machine of the submachine state in the fixture.
//!
//! ```plain
//! initial: Idle
//!
//! Frame
//!   Dock (submachine state of Middle, completes into Idle)
//! Idle
//! ```
//!
//! `Idle` goes to `Dock` through an entry point of `Middle`, or by default. The
//! transition carries the effect "top.incoming" in both cases.

use sotu::blocking::Behavior;
use sotu::prelude::*;
use sotu::submachine::blocking::{self, Binding};
use sotu::submachine::{DispatchFailure, Dispatched, EnterFailure, Entered, Entrance};
use sotu::{CompositeNode, EventMap, HistoryKind, HistoryStore, StateKind, StateNode};

use crate::{Log, middle};

#[derive(Eq, PartialEq, Debug)]
pub enum Input {
    /// `Idle` goes to `Dock` through this entry point of `Middle`.
    Via(middle::Point),
    /// `Idle` goes to `Dock` by default.
    Default,
    /// `Dock` goes to `Idle`.
    Leave,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Error {
    Middle(middle::Error),
}

impl From<middle::Error> for Error {
    fn from(error: middle::Error) -> Self {
        Self::Middle(error)
    }
}

/// The map of `Dock`. No event of the parent crosses into the child.
pub struct Isolated;

impl EventMap<Input, Never> for Isolated {
    fn project(event: Input) -> Result<Never, Input> {
        Err(event)
    }

    fn embed(event: Never) -> Input {
        match event {}
    }
}

/// The target of `Target::submachine`: `Dock` through an entry point.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Entry {
    Dock(Option<middle::Point>),
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum State {
    Idle,
    Dock(Option<middle::State>),
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Composite {
    Frame,
}

/// The history store of the parent. It holds the history of the child only.
#[derive(Default, Debug)]
pub struct History {
    pub dock: middle::History,
}

#[derive(Default, Debug)]
pub struct Top {
    pub middle: middle::Middle,
    /// The parent has a recovery function that enters `Idle`.
    pub recoverable: bool,
}

impl Machine for Top {
    type State = State;
    type CompositeState = Composite;
    type Choice = Never;
    type SubmachineEntry = Entry;
    type History = History;
    type Event = Input;
    type Context<'ctx, 'data: 'ctx> = Log;
    type Effect = &'static str;
    type Error = Error;
    type EntryPoint = Never;
    type ExitPoint = Never;

    fn initial() -> Target<Self> {
        Target::state(State::Idle)
    }

    fn entry_point(entry_point: Never) -> Target<Self> {
        match entry_point {}
    }

    fn choice_parent(choice: &Never) -> Option<Composite> {
        match *choice {}
    }

    fn submachine_parent(entry: &Entry) -> Option<Composite> {
        match entry {
            Entry::Dock(_) => Some(Composite::Frame),
        }
    }
}

impl StateNode<Top> for State {
    fn parent(&self) -> Option<Composite> {
        match self {
            Self::Idle => None,
            Self::Dock(_) => Some(Composite::Frame),
        }
    }

    fn kind(&self) -> StateKind {
        match self {
            Self::Idle => StateKind::Simple,
            Self::Dock(_) => StateKind::Submachine,
        }
    }
}

impl CompositeNode<Top> for Composite {
    fn parent(self) -> Option<Self> {
        None
    }

    fn initial(self) -> Target<Top> {
        Target::state(State::Dock(None))
    }

    fn history(self) -> Option<HistoryKind> {
        None
    }

    fn history_default(self) -> Option<Target<Top>> {
        None
    }
}

impl HistoryStore<Top> for History {
    fn record(&mut self, _composite: Composite, _state: &State) {}

    fn take(&mut self, _composite: Composite) -> Option<State> {
        None
    }
}

pub struct Dock;

impl Binding<Top> for Dock {
    type Child = middle::Middle;
    type Events = Isolated;

    fn machine(parent: &mut Top) -> &mut middle::Middle {
        &mut parent.middle
    }

    fn history(history: &mut History) -> &mut middle::History {
        &mut history.dock
    }

    fn context<'a, 'ctx, 'data: 'ctx>(context: &'a mut Log) -> &'a mut Log {
        context
    }

    fn state(leaf: middle::State) -> State {
        State::Dock(Some(leaf))
    }

    fn leaf(state: State) -> Option<middle::State> {
        match state {
            State::Dock(leaf) => leaf,
            State::Idle => None,
        }
    }

    fn entry(_parent: &mut Top, context: &mut Log) -> Result<(), Error> {
        context.push("dock.entry");

        Ok(())
    }

    fn exit(_parent: &mut Top, context: &mut Log) -> Result<(), Error> {
        context.push("dock.exit");

        Ok(())
    }
}

impl Behavior for Top {
    fn state_event(
        &mut self,
        state: &mut State,
        event: &Input,
        context: &mut Log,
    ) -> Result<Outcome<Self>, Error> {
        Ok(match state {
            State::Idle => {
                context.push("idle.event");

                let entry = match event {
                    Input::Via(point) => Entry::Dock(Some(*point)),
                    Input::Default => Entry::Dock(None),
                    Input::Leave => return Ok(Unhandled),
                };

                Transition(Target::submachine(entry).with("top.incoming"))
            }
            State::Dock(_) => match event {
                Input::Leave => Transition(Target::state(State::Idle).with("top.leave")),
                Input::Via(_) | Input::Default => Unhandled,
            },
        })
    }

    fn state_entry(&mut self, state: &mut State, context: &mut Log) -> Result<(), Error> {
        match state {
            State::Idle => context.push("idle.entry"),
            State::Dock(_) => {}
        }

        Ok(())
    }

    fn composite_event(
        &mut self,
        _composite: Composite,
        _event: &Input,
        _context: &mut Log,
    ) -> Result<Outcome<Self>, Error> {
        Ok(Unhandled)
    }

    fn composite_entry(&mut self, _composite: Composite, context: &mut Log) -> Result<(), Error> {
        context.push("frame.entry");

        Ok(())
    }

    fn state_exit(&mut self, state: &mut State, context: &mut Log) -> Result<(), Error> {
        match state {
            State::Idle => context.push("idle.exit"),
            State::Dock(_) => {}
        }

        Ok(())
    }

    fn composite_exit(&mut self, _composite: Composite, context: &mut Log) -> Result<(), Error> {
        context.push("frame.exit");

        Ok(())
    }

    fn state_completion(
        &mut self,
        state: &mut State,
        context: &mut Log,
    ) -> Result<Outcome<Self>, Error> {
        Ok(match state {
            State::Dock(_) => {
                context.push("dock.completion");

                Transition(Target::state(State::Idle).with("top.completed"))
            }
            State::Idle => Unhandled,
        })
    }

    fn effect(&mut self, effect: &'static str, context: &mut Log) -> Result<(), Error> {
        context.push(effect);

        Ok(())
    }

    fn choice(&mut self, choice: Never, _context: &mut Log) -> Result<Target<Self>, Error> {
        match choice {}
    }

    fn recovery(&mut self, _error: &Error, context: &mut Log) -> Option<Target<Self>> {
        if !self.recoverable {
            return None;
        }

        context.push("top.recovery");

        Some(Target::state(State::Idle))
    }

    fn submachine_dispatch(
        &mut self,
        leaf: &mut Option<State>,
        history: &mut History,
        event: Input,
        context: &mut Log,
    ) -> Result<Dispatched<Self>, DispatchFailure<Self>> {
        match leaf {
            Some(State::Dock(_)) => {
                blocking::dispatch::<Dock, _>(self, leaf, history, event, context)
            }
            Some(State::Idle) | None => Ok(Dispatched::Unhandled(event)),
        }
    }

    fn submachine_enter(
        &mut self,
        entrance: Entrance<Self>,
        history: &mut History,
        context: &mut Log,
    ) -> Result<Entered<Self>, EnterFailure<Self>> {
        match entrance {
            Entrance::State(State::Dock(_)) => {
                blocking::enter::<Dock, _>(self, None, history, context)
            }
            Entrance::Entry(Entry::Dock(entry_point)) => {
                blocking::enter::<Dock, _>(self, entry_point, history, context)
            }
            Entrance::State(state @ State::Idle) => Ok(Entered::State(state)),
        }
    }

    fn submachine_exit(
        &mut self,
        leaf: &mut Option<State>,
        history: &mut History,
        context: &mut Log,
    ) -> Result<(), Error> {
        match leaf {
            Some(State::Dock(_)) => blocking::exit::<Dock, _>(self, leaf, history, context),
            Some(State::Idle) | None => Ok(()),
        }
    }

    fn submachine_completed(&self, state: &State) -> bool {
        match state {
            State::Dock(leaf) => leaf.as_ref().is_some_and(blocking::completed::<Dock, Self>),
            State::Idle => false,
        }
    }
}
