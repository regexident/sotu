//! The awaitable child of the submachine state in the parent fixture.
//!
//! The child has the hierarchy and the behaviors of the blocking child of the
//! blocking fixture, and it shares its types. Each behavior writes its trace
//! entry as the blocking behavior does, and then suspends once.

use sotu::awaitable::Behavior;
use sotu::prelude::*;
use sotu::submachine::awaitable::{self, Binding};
use sotu::submachine::{DispatchFailure, Dispatched, EnterFailure, Entered, Entrance};
use sotu::{CompositeNode, HistoryKind, HistoryStore, StateKind, StateNode, Submachine};

use crate::pending::suspend;
use crate::{Log, awaitable_inner as inner};

pub use crate::blocking_middle::{Choice, Composite, Entry, Error, History, Point, Silent, State};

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
    async fn state_event<'ctx, 'data: 'ctx>(
        &mut self,
        _state: &mut State,
        event: &Never,
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, Error> {
        match *event {}
    }

    async fn composite_event<'ctx, 'data: 'ctx>(
        &mut self,
        _composite: Composite,
        event: &Never,
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, Error> {
        match *event {}
    }

    async fn state_entry<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut State,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        match state {
            State::Core => context.push("core.entry"),
            State::Edge => context.push("edge.entry"),
            State::Slot(_) | State::Done => {}
        }

        suspend().await;

        Ok(())
    }

    async fn composite_entry<'ctx, 'data: 'ctx>(
        &mut self,
        _composite: Composite,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        context.push("shell.entry");
        suspend().await;

        Ok(())
    }

    async fn state_exit<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut State,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        match state {
            State::Core => context.push("core.exit"),
            State::Edge => context.push("edge.exit"),
            State::Slot(_) | State::Done => {}
        }

        suspend().await;

        Ok(())
    }

    async fn composite_exit<'ctx, 'data: 'ctx>(
        &mut self,
        _composite: Composite,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        context.push("shell.exit");
        suspend().await;

        Ok(())
    }

    async fn effect<'ctx, 'data: 'ctx>(
        &mut self,
        effect: &'static str,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        context.push(effect);
        suspend().await;

        match effect {
            "point.fail" => Err(Error::Effect),
            _ => Ok(()),
        }
    }

    async fn state_completion<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut State,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, Error> {
        suspend().await;

        if self.fail_completion && *state == State::Core {
            context.push("core.completion");

            return Err(Error::Completion);
        }

        Ok(Unhandled)
    }

    async fn recovery<'ctx, 'data: 'ctx>(
        &mut self,
        _error: &Error,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Option<Target<Self>> {
        if !self.recoverable {
            return None;
        }

        context.push("middle.recovery");
        suspend().await;

        Some(Target::state(State::Done))
    }

    async fn choice<'ctx, 'data: 'ctx>(
        &mut self,
        choice: Choice,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Target<Self>, Error> {
        match choice {
            Choice::Route => {
                context.push("route.choice");
                suspend().await;

                Ok(Target::state(State::Edge).with("route.edge"))
            }
        }
    }

    async fn submachine_dispatch<'ctx, 'data: 'ctx>(
        &mut self,
        leaf: &mut Option<State>,
        history: &mut History,
        event: Never,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Dispatched<Self>, DispatchFailure<Self>> {
        match leaf {
            Some(State::Slot(_)) => {
                awaitable::dispatch::<Slot, _, _>(self, leaf, history, event, context).await
            }
            Some(State::Core | State::Edge | State::Done) | None => {
                Ok(Dispatched::Unhandled(event))
            }
        }
    }

    async fn submachine_enter<'ctx, 'data: 'ctx>(
        &mut self,
        entrance: Entrance<Self>,
        history: &mut History,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Entered<Self>, EnterFailure<Self>> {
        match entrance {
            Entrance::State(State::Slot(_)) => {
                awaitable::enter::<Slot, _, _>(self, None, history, context).await
            }
            Entrance::Entry(Entry::Slot(entry_point)) => {
                awaitable::enter::<Slot, _, _>(self, entry_point, history, context).await
            }
            Entrance::State(state @ (State::Core | State::Edge | State::Done)) => {
                Ok(Entered::State(state))
            }
        }
    }

    async fn submachine_exit<'ctx, 'data: 'ctx>(
        &mut self,
        leaf: &mut Option<State>,
        history: &mut History,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        match leaf {
            Some(State::Slot(_)) => {
                awaitable::exit::<Slot, _, _>(self, leaf, history, context).await
            }
            Some(State::Core | State::Edge | State::Done) | None => Ok(()),
        }
    }

    fn submachine_completed(&self, state: &State) -> bool {
        match state {
            State::Slot(leaf) => leaf
                .as_ref()
                .is_some_and(awaitable::completed::<Slot, Self>),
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

    async fn entry<'ctx, 'data: 'ctx>(
        _parent: &mut Middle,
        context: &mut <Middle as Machine>::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        context.push("slot.entry");
        suspend().await;

        Ok(())
    }

    async fn exit<'ctx, 'data: 'ctx>(
        _parent: &mut Middle,
        context: &mut <Middle as Machine>::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        context.push("slot.exit");
        suspend().await;

        Ok(())
    }
}
