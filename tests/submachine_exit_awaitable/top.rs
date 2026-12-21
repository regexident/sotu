//! The awaitable machine with the submachine state in the fixture.
//!
//! The hierarchy and the behaviors are those of the blocking machine of the
//! blocking fixture, and the machine shares its types. Each behavior writes its
//! trace entry as the blocking behavior does, and then suspends once. The child
//! is the `Leaver` of the module `leaver` that surrounds this module.

use sotu::awaitable::Behavior;
use sotu::prelude::*;
use sotu::submachine::awaitable::{self, Binding};
use sotu::submachine::{DispatchFailure, Dispatched, EnterFailure, Entered, Entrance};
use sotu::{CompositeNode, HistoryKind, StateKind, StateNode, Submachine};

use super::leaver::{self, Leaver, Same};
use crate::Log;
use crate::pending::suspend;

pub use crate::top::{Choice, Composite, Decision, Entry, Error, Event, Exit, Fault, State};

#[derive(Default, Debug)]
pub struct Top {
    pub leaver: Submachine<Leaver>,
    pub decision: Decision,
    pub fault: Fault,
    /// If `true`, the recovery function names `Landing` as the target.
    pub recovers: bool,
}

impl Machine for Top {
    type State = State;
    type CompositeState = Composite;
    type Choice = Choice;
    type SubmachineEntry = Entry;
    type History = ();
    type Event = Event;
    type Context<'ctx, 'data: 'ctx> = Log;
    type Effect = &'static str;
    type Error = Error;
    type EntryPoint = Never;
    type ExitPoint = Exit;

    fn initial() -> Target<Self> {
        Target::composite(Composite::Frame)
    }

    fn entry_point(entry_point: Never) -> Target<Self> {
        match entry_point {}
    }

    fn choice_parent(choice: &Choice) -> Option<Composite> {
        match choice {
            Choice::Decide => Some(Composite::Frame),
        }
    }

    fn submachine_parent(entry: &Entry) -> Option<Composite> {
        match entry {
            Entry::Dock => Some(Composite::Frame),
        }
    }

    fn discard_submachine(&mut self, state: &State) {
        if state == &State::Dock {
            Submachine::discard(&mut self.leaver);
        }
    }

    fn reset_submachines(&mut self) {
        Submachine::reset(&mut self.leaver);
    }
}

impl StateNode<Top> for State {
    fn parent(&self) -> Option<Composite> {
        match self {
            Self::Dock => Some(Composite::Frame),
            Self::Landing => None,
        }
    }

    fn kind(&self) -> StateKind {
        match self {
            Self::Dock => StateKind::Submachine,
            Self::Landing => StateKind::Simple,
        }
    }
}

impl CompositeNode<Top> for Composite {
    fn parent(self) -> Option<Self> {
        None
    }

    fn initial(self) -> Target<Top> {
        Target::state(State::Dock)
    }

    fn history(self) -> Option<HistoryKind> {
        None
    }

    fn history_default(self) -> Option<Target<Top>> {
        None
    }
}

pub struct Dock;

impl Binding<Top> for Dock {
    type Child = Leaver;
    type Events = Same;

    fn submachine(parent: &Top) -> &Submachine<Leaver> {
        &parent.leaver
    }

    fn submachine_mut(parent: &mut Top) -> &mut Submachine<Leaver> {
        &mut parent.leaver
    }

    fn context<'a, 'ctx, 'data: 'ctx>(context: &'a mut Log) -> &'a mut Log {
        context
    }

    fn exit_point(exit_point: leaver::Exit) -> Target<Top> {
        match exit_point {
            leaver::Exit::Done => Target::state(State::Landing).with("top.landing"),
            leaver::Exit::Abort => Target::state(State::Landing).with("top.aborted"),
            leaver::Exit::Again => Target::submachine(Entry::Dock).with("top.revisit"),
            leaver::Exit::Quit => Target::exit(Exit::Out).with("top.leave"),
            leaver::Exit::Halt => Target::terminate().with("top.terminate"),
            leaver::Exit::Sink => Target::exit(Exit::Down).with("top.sink"),
            leaver::Exit::Decide => Target::choice(Choice::Decide),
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
        parent: &mut Top,
        context: &mut <Top as Machine>::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        context.push("dock.exit");
        suspend().await;

        match parent.fault {
            Fault::DockExit => Err(Error::DockExit),
            Fault::None | Fault::Effect => Ok(()),
        }
    }
}

impl Behavior for Top {
    async fn state_event<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut State,
        _event: &Event,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, Error> {
        let outcome = match state {
            State::Dock => {
                context.push("dock.event");

                Unhandled
            }
            State::Landing => Unhandled,
        };

        suspend().await;

        Ok(outcome)
    }

    async fn state_entry<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut State,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        if matches!(state, State::Landing) {
            context.push("landing.entry");
        }

        suspend().await;

        Ok(())
    }

    async fn composite_event<'ctx, 'data: 'ctx>(
        &mut self,
        _composite: Composite,
        _event: &Event,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, Error> {
        context.push("frame.event");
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

    async fn composite_exit<'ctx, 'data: 'ctx>(
        &mut self,
        _composite: Composite,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        context.push("frame.exit");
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

        match self.fault {
            Fault::Effect => Err(Error::Effect),
            Fault::None | Fault::DockExit => Ok(()),
        }
    }

    async fn recovery<'ctx, 'data: 'ctx>(
        &mut self,
        _error: &Error,
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Option<Target<Self>> {
        suspend().await;

        self.recovers.then(|| Target::state(State::Landing))
    }

    async fn choice<'ctx, 'data: 'ctx>(
        &mut self,
        choice: Choice,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Target<Self>, Error> {
        match choice {
            Choice::Decide => {
                context.push("top.choice");
                suspend().await;

                match self.decision {
                    Decision::Land => Ok(Target::state(State::Landing).with("top.decided")),
                    Decision::Revisit => Ok(Target::submachine(Entry::Dock).with("top.decided")),
                    Decision::Fail => Err(Error::Choice),
                }
            }
        }
    }

    async fn submachine_dispatch<'ctx, 'data: 'ctx>(
        &mut self,
        state: &State,
        event: Event,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Dispatched<Self>, DispatchFailure<Self>> {
        match state {
            State::Dock => awaitable::dispatch::<Dock, _, _>(self, event, context).await,
            State::Landing => Ok(Dispatched::Unhandled(event)),
        }
    }

    async fn submachine_enter<'ctx, 'data: 'ctx>(
        &mut self,
        entrance: Entrance<Self>,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Entered<Self>, EnterFailure<Self>> {
        match entrance {
            Entrance::State(State::Dock) | Entrance::Entry(Entry::Dock) => {
                awaitable::enter::<Dock, _, _>(self, State::Dock, None, context).await
            }
            Entrance::State(state @ State::Landing) => Ok(Entered::State(state)),
        }
    }

    async fn submachine_exit<'ctx, 'data: 'ctx>(
        &mut self,
        state: &State,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        match state {
            State::Dock => awaitable::exit::<Dock, _, _>(self, context).await,
            State::Landing => Ok(()),
        }
    }

    fn submachine_completed(&self, _state: &State) -> bool {
        false
    }
}
