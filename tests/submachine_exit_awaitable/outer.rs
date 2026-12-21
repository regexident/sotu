//! The awaitable root machine of the nested fixture.
//!
//! The hierarchy and the behaviors are those of the blocking root machine of
//! the blocking fixture, and the machine shares its types. Each behavior writes
//! its trace entry as the blocking behavior does, and then suspends once. The
//! child is the `Top` of the module `top` that surrounds this module.

use sotu::awaitable::Behavior;
use sotu::prelude::*;
use sotu::submachine::awaitable::{self, Binding};
use sotu::submachine::{DispatchFailure, Dispatched, EnterFailure, Entered, Entrance};
use sotu::{CompositeNode, HistoryKind, StateKind, StateNode, Submachine};

use super::top::{self, Event, Top};
use crate::Log;
use crate::leaver::Same;
use crate::pending::suspend;

pub use crate::outer::{Composite, Error, Fault, State};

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

    async fn entry<'ctx, 'data: 'ctx>(
        _parent: &mut Outer,
        context: &mut <Outer as Machine>::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        context.push("slot.entry");
        suspend().await;

        Ok(())
    }

    async fn exit<'ctx, 'data: 'ctx>(
        parent: &mut Outer,
        context: &mut <Outer as Machine>::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        context.push("slot.exit");
        suspend().await;

        match parent.fault {
            Fault::SlotExit => Err(Error::SlotExit),
            Fault::None => Ok(()),
        }
    }
}

impl Behavior for Outer {
    async fn state_event<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut State,
        _event: &Event,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, Error> {
        let outcome = match state {
            State::Slot => {
                context.push("slot.event");

                Unhandled
            }
            State::Harbor => Unhandled,
        };

        suspend().await;

        Ok(outcome)
    }

    async fn state_entry<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut State,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        if matches!(state, State::Harbor) {
            context.push("harbor.entry");
        }

        suspend().await;

        Ok(())
    }

    async fn composite_event<'ctx, 'data: 'ctx>(
        &mut self,
        _composite: Composite,
        _event: &Event,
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
        context.push("shell.entry");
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

        Ok(())
    }

    async fn recovery<'ctx, 'data: 'ctx>(
        &mut self,
        _error: &Error,
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Option<Target<Self>> {
        suspend().await;

        self.recovers.then(|| Target::state(State::Harbor))
    }

    async fn choice<'ctx, 'data: 'ctx>(
        &mut self,
        choice: Never,
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Target<Self>, Error> {
        match choice {}
    }

    async fn submachine_dispatch<'ctx, 'data: 'ctx>(
        &mut self,
        state: &State,
        event: Event,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Dispatched<Self>, DispatchFailure<Self>> {
        match state {
            State::Slot => awaitable::dispatch::<Slot, _, _>(self, event, context).await,
            State::Harbor => Ok(Dispatched::Unhandled(event)),
        }
    }

    async fn submachine_enter<'ctx, 'data: 'ctx>(
        &mut self,
        entrance: Entrance<Self>,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Entered<Self>, EnterFailure<Self>> {
        match entrance {
            Entrance::State(State::Slot) => {
                awaitable::enter::<Slot, _, _>(self, State::Slot, None, context).await
            }
            Entrance::Entry(entry) => match entry {},
            Entrance::State(state @ State::Harbor) => Ok(Entered::State(state)),
        }
    }

    async fn submachine_exit<'ctx, 'data: 'ctx>(
        &mut self,
        state: &State,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        match state {
            State::Slot => awaitable::exit::<Slot, _, _>(self, context).await,
            State::Harbor => Ok(()),
        }
    }

    fn submachine_completed(&self, _state: &State) -> bool {
        false
    }
}
