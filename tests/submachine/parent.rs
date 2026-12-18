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
//! DockB (submachine state of Child, has no completion function)
//! ```
//!
//! `DockA` uses the `Probe` event map and `DockB` uses an event map that the
//! fixture implements. Every behavior writes its name to the context.

use sotu::blocking::Behavior;
use sotu::prelude::*;
use sotu::submachine::blocking::{self, Binding};
use sotu::submachine::{DispatchFailure, Dispatched, EnterFailure, Entered, Entrance};
use sotu::{
    CompositeNode, EventMap, HistoryKind, HistoryStore, Probe, StateKind, StateNode, SubEvent,
    Submachine,
};

use super::child::{self, Child};

#[derive(Eq, PartialEq, Debug)]
pub enum Input {
    /// An event for the child of `DockA`.
    A(child::Input),
    /// An event for the child of `DockB`.
    B(child::Input),
    /// Handled by the handler of the active submachine state.
    DockOnly,
    /// Handled by `Group`.
    GroupOnly,
    /// `Group` goes to `Idle`.
    Leave,
    /// Every state except `Group` goes to `DockA`.
    ToA,
    /// Every state except `Group` goes to `DockB`.
    ToB,
    /// Every state except `Group` goes to `DockA` with `Target::submachine`.
    EntryA,
    /// Every state except `Group` goes to `DockB` with `Target::submachine`.
    EntryB,
    /// Every state except `Group` goes to the history of `Group`.
    ToGroupHistory,
    /// Every state except `Group` answers with a local transition to `Idle`.
    Local,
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

/// The event map of `DockB`, which a hand-written parent can implement in place
/// of `Probe`.
pub struct MapB;

impl EventMap<Input, child::Input> for MapB {
    fn project(event: Input) -> Result<child::Input, Input> {
        match event {
            Input::B(event) => Ok(event),
            event => Err(event),
        }
    }

    fn embed(event: child::Input) -> Input {
        Input::B(event)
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

/// The targets that enter a submachine state without naming a configuration of
/// its child.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Entry {
    DockA,
    DockB,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum State {
    Idle,
    Held,
    DockA(Option<child::State>),
    DockB(Option<child::State>),
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Composite {
    Group,
}

#[derive(Default, Clone, Eq, PartialEq, Debug)]
pub struct History {
    pub group: Option<State>,
}

/// The parent. It owns one child for each submachine state.
#[derive(Default, Debug)]
pub struct Parent {
    pub dock_a: Submachine<Child>,
    pub dock_b: Submachine<Child>,
    /// The parent has a recovery function that enters `Idle`.
    pub recoverable: bool,
    /// The error that the recovery function received.
    pub seen: Option<Error>,
}

impl Machine for Parent {
    type State = State;
    type CompositeState = Composite;
    type Choice = Never;
    type SubmachineEntry = Entry;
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

    fn submachine_parent(entry: &Entry) -> Option<Composite> {
        match entry {
            Entry::DockA => Some(Composite::Group),
            Entry::DockB => None,
        }
    }

    fn discard_submachine(&mut self, state: &State) {
        match state {
            State::DockA(_) => self.dock_a.discard(),
            State::DockB(_) => self.dock_b.discard(),
            State::Idle | State::Held => {}
        }
    }

    fn reset_submachines(&mut self) {
        Submachine::reset(&mut self.dock_a);
        Submachine::reset(&mut self.dock_b);
    }
}

impl StateNode<Parent> for State {
    fn parent(&self) -> Option<Composite> {
        match self {
            Self::Held | Self::DockA(_) => Some(Composite::Group),
            Self::Idle | Self::DockB(_) => None,
        }
    }

    fn kind(&self) -> StateKind {
        match self {
            Self::Idle | Self::Held => StateKind::Simple,
            Self::DockA(_) | Self::DockB(_) => StateKind::Submachine,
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

    fn submachine(parent: &Parent) -> &Submachine<Child> {
        &parent.dock_a
    }

    fn submachine_mut(parent: &mut Parent) -> &mut Submachine<Child> {
        &mut parent.dock_a
    }

    fn context<'a, 'ctx, 'data: 'ctx>(
        context: &'a mut Vec<&'static str>,
    ) -> &'a mut Vec<&'static str> {
        context
    }

    fn state(leaf: child::State) -> State {
        State::DockA(Some(leaf))
    }

    fn leaf(state: State) -> Option<child::State> {
        match state {
            State::DockA(leaf) => leaf,
            State::Idle | State::Held | State::DockB(_) => None,
        }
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

pub struct DockB;

impl Binding<Parent> for DockB {
    type Child = Child;
    type Events = MapB;

    fn submachine(parent: &Parent) -> &Submachine<Child> {
        &parent.dock_b
    }

    fn submachine_mut(parent: &mut Parent) -> &mut Submachine<Child> {
        &mut parent.dock_b
    }

    fn context<'a, 'ctx, 'data: 'ctx>(
        context: &'a mut Vec<&'static str>,
    ) -> &'a mut Vec<&'static str> {
        context
    }

    fn state(leaf: child::State) -> State {
        State::DockB(Some(leaf))
    }

    fn leaf(state: State) -> Option<child::State> {
        match state {
            State::DockB(leaf) => leaf,
            State::Idle | State::Held | State::DockA(_) => None,
        }
    }

    fn entry(_parent: &mut Parent, context: &mut Vec<&'static str>) -> Result<(), Error> {
        context.push("b.entry");

        Ok(())
    }

    fn exit(_parent: &mut Parent, context: &mut Vec<&'static str>) -> Result<(), Error> {
        context.push("b.exit");

        Ok(())
    }
}

// MARK: Behavior

/// The transitions that each state except `Group` takes for the `To` events.
fn route(event: &Input) -> Outcome<Parent> {
    match event {
        Input::ToA => Transition(Target::state(State::DockA(None)).with("to_a")),
        Input::ToB => Transition(Target::state(State::DockB(None)).with("to_b")),
        Input::EntryA => Transition(Target::submachine(Entry::DockA).with("entry_a")),
        Input::EntryB => Transition(Target::submachine(Entry::DockB).with("entry_b")),
        Input::ToGroupHistory => Transition(Target::history(Composite::Group).with("to_group")),
        Input::Local => LocalTransition(Target::state(State::Idle).with("local")),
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
                    Input::A(child::Input::Conflict) => {
                        Transition(Target::state(State::Idle).with("a.conflict"))
                    }
                    _ => route(event),
                }
            }
            State::DockB(_) => {
                context.push("b.event");

                match event {
                    Input::DockOnly
                    | Input::B(child::Input::Common | child::Input::Step)
                    | Input::B(child::Input::Winner(child::Who::Dock)) => Handled,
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
            Input::A(child::Input::Conflict) => {
                Transition(Target::state(State::Idle).with("group.conflict"))
            }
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
            State::DockA(_) | State::DockB(_) => {}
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
            State::DockA(_) | State::DockB(_) => {}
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

    fn recovery(&mut self, error: &Error, context: &mut Vec<&'static str>) -> Option<Target<Self>> {
        if !self.recoverable {
            return None;
        }

        context.push("parent.recovery");
        self.seen = Some(*error);

        Some(Target::state(State::Idle))
    }

    fn submachine_dispatch(
        &mut self,
        leaf: &mut Option<State>,
        history: &mut History,
        event: Input,
        context: &mut Vec<&'static str>,
    ) -> Result<Dispatched<Self>, DispatchFailure<Self>> {
        match leaf {
            Some(State::DockA(_)) => {
                blocking::dispatch::<DockA, _>(self, leaf, history, event, context)
            }
            Some(State::DockB(_)) => {
                blocking::dispatch::<DockB, _>(self, leaf, history, event, context)
            }
            Some(State::Idle | State::Held) | None => Ok(Dispatched::Unhandled(event)),
        }
    }

    fn submachine_enter(
        &mut self,
        entrance: Entrance<Self>,
        history: &mut History,
        context: &mut Vec<&'static str>,
    ) -> Result<Entered<Self>, EnterFailure<Self>> {
        match entrance {
            Entrance::State(State::DockA(_)) | Entrance::Entry(Entry::DockA) => {
                blocking::enter::<DockA, _>(self, None, history, context)
            }
            Entrance::State(State::DockB(_)) | Entrance::Entry(Entry::DockB) => {
                blocking::enter::<DockB, _>(self, None, history, context)
            }
            Entrance::State(state @ (State::Idle | State::Held)) => Ok(Entered::State(state)),
        }
    }

    fn submachine_exit(
        &mut self,
        leaf: &mut Option<State>,
        history: &mut History,
        context: &mut Vec<&'static str>,
    ) -> Result<(), Error> {
        match leaf {
            Some(State::DockA(_)) => blocking::exit::<DockA, _>(self, leaf, history, context),
            Some(State::DockB(_)) => blocking::exit::<DockB, _>(self, leaf, history, context),
            Some(State::Idle | State::Held) | None => Ok(()),
        }
    }

    fn submachine_completed(&self, state: &State) -> bool {
        match state {
            State::DockA(leaf) => leaf
                .as_ref()
                .is_some_and(blocking::completed::<DockA, Self>),
            State::DockB(leaf) => leaf
                .as_ref()
                .is_some_and(blocking::completed::<DockB, Self>),
            State::Idle | State::Held => false,
        }
    }
}
