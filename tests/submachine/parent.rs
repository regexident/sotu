//! The parent machine of the submachine fixture, written by hand with the
//! public items of the library.
//!
//! ```plain
//! initial: Idle
//!
//! Group (shallow history, default: Held)
//!   Held
//!   DockA (submachine state of Child, completes into Idle)
//! Idle
//! ```
//!
//! `DockA` uses the `Probe` event map. Every behavior writes its name to the
//! context.

use sotu::blocking::Behavior;
use sotu::prelude::*;
use sotu::submachine::blocking::{self, Binding};
use sotu::submachine::{DispatchFailure, Dispatched, EnterFailure, Entered};
use sotu::{CompositeNode, HistoryKind, HistoryStore, Probe, StateKind, StateNode, SubEvent};

use super::child::{self, Child};

#[derive(Eq, PartialEq, Debug)]
pub enum Input {
    /// An event for the child of `DockA`.
    A(child::Input),
    /// Handled by the handler of the active submachine state.
    DockOnly,
    /// Handled by `Group`.
    GroupOnly,
    /// `Group` goes to `Idle`.
    Leave,
    /// Every state except `Group` goes to `DockA`.
    ToA,
    /// Handled by no state.
    Stray,
}

impl SubEvent<Input> for child::Input {
    fn project(event: Input) -> Result<Self, Input> {
        match event {
            Input::A(event) => Ok(event),
            event => Err(event),
        }
    }

    fn embed(self) -> Input {
        Input::A(self)
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Error {
    Child(child::Error),
}

impl From<child::Error> for Error {
    fn from(error: child::Error) -> Self {
        Self::Child(error)
    }
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum State {
    Idle,
    Held,
    DockA(Option<child::State>),
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Composite {
    Group,
}

#[derive(Default, Clone, Eq, PartialEq, Debug)]
pub struct History {
    pub group: Option<State>,
    pub dock_a: child::History,
}

/// The parent. It owns one child for each submachine state.
#[derive(Default, Debug)]
pub struct Parent {
    pub dock_a: Child,
}

impl Machine for Parent {
    type State = State;
    type CompositeState = Composite;
    type Choice = Never;
    type SubmachineEntry = Never;
    type History = History;
    type Event = Input;
    type Context<'ctx, 'data: 'ctx> = Vec<&'static str>;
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
}

impl StateNode<Parent> for State {
    fn parent(&self) -> Option<Composite> {
        match self {
            Self::Held | Self::DockA(_) => Some(Composite::Group),
            Self::Idle => None,
        }
    }

    fn kind(&self) -> StateKind {
        match self {
            Self::Idle | Self::Held => StateKind::Simple,
            Self::DockA(_) => StateKind::Submachine,
        }
    }
}

impl CompositeNode<Parent> for Composite {
    fn parent(self) -> Option<Self> {
        None
    }

    fn initial(self) -> Target<Parent> {
        Target::state(State::Held)
    }

    fn history(self) -> Option<HistoryKind> {
        Some(HistoryKind::Shallow)
    }

    fn history_default(self) -> Option<Target<Parent>> {
        Some(Target::state(State::Held))
    }
}

impl HistoryStore<Parent> for History {
    fn record(&mut self, _composite: Composite, state: &State) {
        self.group = Some(state.clone());
    }

    fn take(&mut self, _composite: Composite) -> Option<State> {
        self.group.take()
    }
}

// MARK: Bindings

pub struct DockA;

impl Binding<Parent> for DockA {
    type Child = Child;
    type Events = Probe;

    fn machine(parent: &mut Parent) -> &mut Child {
        &mut parent.dock_a
    }

    fn history(history: &mut History) -> &mut child::History {
        &mut history.dock_a
    }

    fn context<'a, 'ctx, 'data: 'ctx>(
        context: &'a mut Vec<&'static str>,
    ) -> &'a mut Vec<&'static str> {
        context
    }

    fn state(leaf: Option<child::State>) -> State {
        State::DockA(leaf)
    }

    fn entry(_parent: &mut Parent, context: &mut Vec<&'static str>) -> Result<(), Error> {
        context.push("a.entry");

        Ok(())
    }

    fn exit(_parent: &mut Parent, context: &mut Vec<&'static str>) -> Result<(), Error> {
        context.push("a.exit");

        Ok(())
    }
}

// MARK: Behavior

/// The transitions that each state except `Group` takes for the `To` events.
fn route(event: &Input) -> Outcome<Parent> {
    match event {
        Input::ToA => Transition(Target::state(State::DockA(None)).with("to_a")),
        _ => Unhandled,
    }
}

impl Behavior for Parent {
    fn state_event(
        &mut self,
        state: &mut State,
        event: &Input,
        context: &mut Vec<&'static str>,
    ) -> Result<Outcome<Self>, Error> {
        Ok(match state {
            State::Idle => {
                context.push("idle.event");

                route(event)
            }
            State::Held => {
                context.push("held.event");

                route(event)
            }
            State::DockA(_) => {
                context.push("a.event");

                match event {
                    Input::DockOnly
                    | Input::A(child::Input::Common | child::Input::Step)
                    | Input::A(child::Input::Winner(child::Who::Dock)) => Handled,
                    _ => route(event),
                }
            }
        })
    }

    fn composite_event(
        &mut self,
        _composite: Composite,
        event: &Input,
        context: &mut Vec<&'static str>,
    ) -> Result<Outcome<Self>, Error> {
        context.push("group.event");

        Ok(match event {
            Input::GroupOnly
            | Input::A(child::Input::Common)
            | Input::A(child::Input::Winner(child::Who::Group)) => Handled,
            Input::Leave => Transition(Target::state(State::Idle).with("leave")),
            _ => Unhandled,
        })
    }

    fn state_entry(
        &mut self,
        state: &mut State,
        context: &mut Vec<&'static str>,
    ) -> Result<(), Error> {
        match state {
            State::Idle => context.push("idle.entry"),
            State::Held => context.push("held.entry"),
            State::DockA(_) => {}
        }

        Ok(())
    }

    fn composite_entry(
        &mut self,
        _composite: Composite,
        context: &mut Vec<&'static str>,
    ) -> Result<(), Error> {
        context.push("group.entry");

        Ok(())
    }

    fn state_exit(
        &mut self,
        state: &mut State,
        context: &mut Vec<&'static str>,
    ) -> Result<(), Error> {
        match state {
            State::Idle => context.push("idle.exit"),
            State::Held => context.push("held.exit"),
            State::DockA(_) => {}
        }

        Ok(())
    }

    fn composite_exit(
        &mut self,
        _composite: Composite,
        context: &mut Vec<&'static str>,
    ) -> Result<(), Error> {
        context.push("group.exit");

        Ok(())
    }

    fn state_completion(
        &mut self,
        state: &mut State,
        context: &mut Vec<&'static str>,
    ) -> Result<Outcome<Self>, Error> {
        Ok(match state {
            State::DockA(_) => {
                context.push("a.completion");

                Transition(Target::state(State::Idle).with("a.completed"))
            }
            _ => Unhandled,
        })
    }

    fn effect(
        &mut self,
        effect: &'static str,
        context: &mut Vec<&'static str>,
    ) -> Result<(), Error> {
        context.push(effect);

        Ok(())
    }

    fn choice(
        &mut self,
        choice: Never,
        _context: &mut Vec<&'static str>,
    ) -> Result<Target<Self>, Error> {
        match choice {}
    }

    fn submachine_dispatch(
        &mut self,
        state: &mut State,
        history: &mut History,
        event: Input,
        context: &mut Vec<&'static str>,
    ) -> Result<Dispatched<Self>, DispatchFailure<Self>> {
        match state {
            State::DockA(leaf) => {
                blocking::dispatch::<DockA, _>(self, leaf, history, event, context)
            }
            State::Idle | State::Held => Ok(Dispatched::Unhandled(event)),
        }
    }

    fn submachine_enter(
        &mut self,
        state: State,
        history: &mut History,
        context: &mut Vec<&'static str>,
    ) -> Result<Entered<Self>, EnterFailure<Self>> {
        match state {
            State::DockA(_) => blocking::enter::<DockA, _>(self, history, context),
            State::Idle | State::Held => Ok(Entered::State(state)),
        }
    }

    fn submachine_exit(
        &mut self,
        state: &mut State,
        history: &mut History,
        context: &mut Vec<&'static str>,
    ) -> Result<(), Error> {
        match state {
            State::DockA(leaf) => blocking::exit::<DockA, _>(self, leaf, history, context),
            State::Idle | State::Held => Ok(()),
        }
    }

    fn submachine_completed(&self, state: &State) -> bool {
        match state {
            State::DockA(leaf) => blocking::completed::<DockA, Self>(leaf),
            State::Idle | State::Held => false,
        }
    }
}
