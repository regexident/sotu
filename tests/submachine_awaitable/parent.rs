//! The awaitable parent machine of the submachine fixture, written by hand with
//! the public items of the library.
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
//! The hierarchy, the data and the behaviors are those of the blocking parent
//! of the blocking fixture. Each behavior writes its trace entries as the
//! blocking behavior does, and then suspends once. `DockA` uses the `Probe`
//! event map and `DockB` uses an event map that the fixture implements. The
//! child is the `Child` of the module `child` that surrounds this module.

use sotu::awaitable::Behavior;
use sotu::prelude::*;
use sotu::submachine::awaitable;
use sotu::submachine::{DispatchFailure, Dispatched, EnterFailure, Entered, Entrance};
use sotu::{CompositeNode, EventMap, HistoryKind, HistoryStore, StateKind, StateNode, SubEvent, Submachine};

use super::bindings::{DockA, DockB};
use super::child::{self, Child};
use crate::pending::suspend;

type Trace = Vec<&'static str>;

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
    type Context<'ctx, 'data: 'ctx> = Trace;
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
            State::DockA(_) => Submachine::discard(&mut self.dock_a),
            State::DockB(_) => Submachine::discard(&mut self.dock_b),
            _ => {}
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

// MARK: Behaviors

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

/// The behaviors without the suspension. A behavior of the trait calls its
/// function, and then it suspends.
impl Parent {
    fn event(state: &State, event: &Input, trace: &mut Trace) -> Outcome<Self> {
        match state {
            State::Idle => {
                trace.push("idle.event");

                route(event)
            }
            State::Held => {
                trace.push("held.event");

                route(event)
            }
            State::DockA(_) => {
                trace.push("a.event");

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
                trace.push("b.event");

                match event {
                    Input::DockOnly
                    | Input::B(child::Input::Common | child::Input::Step)
                    | Input::B(child::Input::Winner(child::Who::Dock)) => Handled,
                    _ => route(event),
                }
            }
        }
    }

    fn composite_outcome(event: &Input, trace: &mut Trace) -> Outcome<Self> {
        trace.push("group.event");

        match event {
            Input::GroupOnly
            | Input::A(child::Input::Common)
            | Input::A(child::Input::Winner(child::Who::Group)) => Handled,
            Input::Leave => Transition(Target::state(State::Idle).with("leave")),
            Input::A(child::Input::Conflict) => {
                Transition(Target::state(State::Idle).with("group.conflict"))
            }
            _ => Unhandled,
        }
    }

    fn entry(state: &State, trace: &mut Trace) {
        match state {
            State::Idle => trace.push("idle.entry"),
            State::Held => trace.push("held.entry"),
            State::DockA(_) | State::DockB(_) => {}
        }
    }

    fn exit(state: &State, trace: &mut Trace) {
        match state {
            State::Idle => trace.push("idle.exit"),
            State::Held => trace.push("held.exit"),
            State::DockA(_) | State::DockB(_) => {}
        }
    }

    fn completion(state: &State, trace: &mut Trace) -> Outcome<Self> {
        match state {
            State::DockA(_) => {
                trace.push("a.completion");

                Transition(Target::state(State::Idle).with("a.completed"))
            }
            _ => Unhandled,
        }
    }
}

impl Behavior for Parent {
    async fn state_event<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut State,
        event: &Input,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, Error> {
        let outcome = Self::event(state, event, context);

        suspend().await;

        Ok(outcome)
    }

    async fn composite_event<'ctx, 'data: 'ctx>(
        &mut self,
        _composite: Composite,
        event: &Input,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, Error> {
        let outcome = Self::composite_outcome(event, context);

        suspend().await;

        Ok(outcome)
    }

    async fn state_entry<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut State,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        Self::entry(state, context);
        suspend().await;

        Ok(())
    }

    async fn composite_entry<'ctx, 'data: 'ctx>(
        &mut self,
        _composite: Composite,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        context.push("group.entry");
        suspend().await;

        Ok(())
    }

    async fn state_exit<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut State,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        Self::exit(state, context);
        suspend().await;

        Ok(())
    }

    async fn composite_exit<'ctx, 'data: 'ctx>(
        &mut self,
        _composite: Composite,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        context.push("group.exit");
        suspend().await;

        Ok(())
    }

    async fn state_completion<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut State,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, Error> {
        let outcome = Self::completion(state, context);

        suspend().await;

        Ok(outcome)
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

    async fn recovery<'ctx, 'data: 'ctx>(
        &mut self,
        error: &Error,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Option<Target<Self>> {
        if !self.recoverable {
            return None;
        }

        context.push("parent.recovery");
        self.seen = Some(*error);
        suspend().await;

        Some(Target::state(State::Idle))
    }

    async fn submachine_dispatch<'ctx, 'data: 'ctx>(
        &mut self,
        leaf: &mut Option<State>,
        history: &mut History,
        event: Input,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Dispatched<Self>, DispatchFailure<Self>> {
        match leaf {
            Some(State::DockA(_)) => {
                awaitable::dispatch::<DockA, _, _>(self, leaf, history, event, context).await
            }
            Some(State::DockB(_)) => {
                awaitable::dispatch::<DockB, _, _>(self, leaf, history, event, context).await
            }
            Some(State::Idle | State::Held) | None => Ok(Dispatched::Unhandled(event)),
        }
    }

    async fn submachine_enter<'ctx, 'data: 'ctx>(
        &mut self,
        entrance: Entrance<Self>,
        history: &mut History,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Entered<Self>, EnterFailure<Self>> {
        match entrance {
            Entrance::State(State::DockA(_)) | Entrance::Entry(Entry::DockA) => {
                awaitable::enter::<DockA, _, _>(self, None, history, context).await
            }
            Entrance::State(State::DockB(_)) | Entrance::Entry(Entry::DockB) => {
                awaitable::enter::<DockB, _, _>(self, None, history, context).await
            }
            Entrance::State(state @ (State::Idle | State::Held)) => Ok(Entered::State(state)),
        }
    }

    async fn submachine_exit<'ctx, 'data: 'ctx>(
        &mut self,
        leaf: &mut Option<State>,
        history: &mut History,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        match leaf {
            Some(State::DockA(_)) => {
                awaitable::exit::<DockA, _, _>(self, leaf, history, context).await
            }
            Some(State::DockB(_)) => {
                awaitable::exit::<DockB, _, _>(self, leaf, history, context).await
            }
            Some(State::Idle | State::Held) | None => Ok(()),
        }
    }

    fn submachine_completed(&self, state: &State) -> bool {
        match state {
            State::DockA(leaf) => leaf
                .as_ref()
                .is_some_and(awaitable::completed::<DockA, Self>),
            State::DockB(leaf) => leaf
                .as_ref()
                .is_some_and(awaitable::completed::<DockB, Self>),
            State::Idle | State::Held => false,
        }
    }
}
