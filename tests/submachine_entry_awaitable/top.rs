//! The awaitable parent machine of the submachine state in the fixture.
//!
//! The hierarchy and the behaviors are those of the blocking parent of the
//! blocking fixture. Each behavior writes its trace entry as the blocking
//! behavior does, and then suspends once. The child is the `Middle` of the
//! module `middle` that surrounds this module.
//!
//! ```plain
//! initial: Idle
//!
//! Frame
//!   Dock (submachine state of Middle, completes into Idle)
//! Idle
//! ```

use sotu::awaitable::Behavior;
use sotu::prelude::*;
use sotu::submachine::awaitable::{self, Binding};
use sotu::submachine::{DispatchFailure, Dispatched, EnterFailure, Entered, Entrance};
use sotu::{CompositeNode, EventMap, HistoryKind, HistoryStore, StateKind, StateNode};

use super::middle;
use crate::Log;
use crate::pending::suspend;

#[derive(Eq, PartialEq, Debug)]
pub enum Input {
    /// `Idle` goes to `Dock` through this entry point of `Middle`.
    Via(middle::Point),
    /// `Idle` goes to `Dock` by default.
    Default,
    /// `Dock` goes to `Idle`.
    Leave,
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

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Error {
    Middle(middle::Error),
}

impl From<middle::Error> for Error {
    fn from(error: middle::Error) -> Self {
        Self::Middle(error)
    }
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

    async fn entry<'ctx, 'data: 'ctx>(
        _parent: &mut Top,
        context: &mut <Top as Machine>::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        context.push("dock.entry");
        suspend().await;

        Ok(())
    }

    async fn exit<'ctx, 'data: 'ctx>(
        _parent: &mut Top,
        context: &mut <Top as Machine>::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        context.push("dock.exit");
        suspend().await;

        Ok(())
    }
}

impl Behavior for Top {
    async fn state_event<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut State,
        event: &Input,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, Error> {
        let outcome = match state {
            State::Idle => {
                context.push("idle.event");

                match event {
                    Input::Via(point) => Transition(
                        Target::submachine(Entry::Dock(Some(*point))).with("top.incoming"),
                    ),
                    Input::Default => {
                        Transition(Target::submachine(Entry::Dock(None)).with("top.incoming"))
                    }
                    Input::Leave => Unhandled,
                }
            }
            State::Dock(_) => match event {
                Input::Leave => Transition(Target::state(State::Idle).with("top.leave")),
                Input::Via(_) | Input::Default => Unhandled,
            },
        };

        suspend().await;

        Ok(outcome)
    }

    async fn state_entry<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut State,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        match state {
            State::Idle => context.push("idle.entry"),
            State::Dock(_) => {}
        }

        suspend().await;

        Ok(())
    }

    async fn composite_event<'ctx, 'data: 'ctx>(
        &mut self,
        _composite: Composite,
        _event: &Input,
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, Error> {
        suspend().await;

        Ok(Unhandled)
    }

    async fn composite_entry<'ctx, 'data: 'ctx>(
        &mut self,
        _composite: Composite,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        context.push("frame.entry");
        suspend().await;

        Ok(())
    }

    async fn state_exit<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut State,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        match state {
            State::Idle => context.push("idle.exit"),
            State::Dock(_) => {}
        }

        suspend().await;

        Ok(())
    }

    async fn composite_exit<'ctx, 'data: 'ctx>(
        &mut self,
        _composite: Composite,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        context.push("frame.exit");
        suspend().await;

        Ok(())
    }

    async fn state_completion<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut State,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, Error> {
        let outcome = match state {
            State::Dock(_) => {
                context.push("dock.completion");

                Transition(Target::state(State::Idle).with("top.completed"))
            }
            State::Idle => Unhandled,
        };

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
        _error: &Error,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Option<Target<Self>> {
        if !self.recoverable {
            return None;
        }

        context.push("top.recovery");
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
            Some(State::Dock(_)) => {
                awaitable::dispatch::<Dock, _, _>(self, leaf, history, event, context).await
            }
            Some(State::Idle) | None => Ok(Dispatched::Unhandled(event)),
        }
    }

    async fn submachine_enter<'ctx, 'data: 'ctx>(
        &mut self,
        entrance: Entrance<Self>,
        history: &mut History,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Entered<Self>, EnterFailure<Self>> {
        match entrance {
            Entrance::State(State::Dock(_)) => {
                awaitable::enter::<Dock, _, _>(self, None, history, context).await
            }
            Entrance::Entry(Entry::Dock(entry_point)) => {
                awaitable::enter::<Dock, _, _>(self, entry_point, history, context).await
            }
            Entrance::State(state @ State::Idle) => Ok(Entered::State(state)),
        }
    }

    async fn submachine_exit<'ctx, 'data: 'ctx>(
        &mut self,
        leaf: &mut Option<State>,
        history: &mut History,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        match leaf {
            Some(State::Dock(_)) => {
                awaitable::exit::<Dock, _, _>(self, leaf, history, context).await
            }
            Some(State::Idle) | None => Ok(()),
        }
    }

    fn submachine_completed(&self, state: &State) -> bool {
        match state {
            State::Dock(leaf) => leaf
                .as_ref()
                .is_some_and(awaitable::completed::<Dock, Self>),
            State::Idle => false,
        }
    }
}
