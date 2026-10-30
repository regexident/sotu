//! The awaitable child of the submachine states in the parent fixture.
//!
//! The child has the hierarchy, the data and the behaviors of the blocking
//! child of the blocking fixture, and it shares its types. Each behavior writes
//! its trace entries as the blocking behavior does, and then suspends once.

use sotu::awaitable::Behavior;
use sotu::prelude::*;
use sotu::{CompositeNode, HistoryKind, HistoryStore, StateKind, StateNode};

use crate::pending::suspend;

pub use crate::blocking_child::{Composite, Error, History, Input, State, Who};

type Trace = Vec<&'static str>;

/// The data of a child. Each submachine state of the parent has its own value.
/// The fields have the meaning that they have in the blocking child.
#[derive(Default, Debug)]
pub struct Child {
    pub quick: bool,
    pub recoverable: bool,
    pub recover_to_done: bool,
    pub recover_to_terminate: bool,
    pub stop_on_completion: bool,
    pub fail_completion: Option<State>,
    pub fail_entry: bool,
    pub fail_exit: bool,
    pub entered: u32,
}

impl Machine for Child {
    type State = State;
    type CompositeState = Composite;
    type Choice = Never;
    type SubmachineEntry = Never;
    type History = History;
    type Event = Input;
    type Context<'ctx, 'data: 'ctx> = Trace;
    type Effect = &'static str;
    type Error = Error;
    type EntryPoint = Never;
    type ExitPoint = Never;

    fn initial() -> Target<Self> {
        Target::history(Composite::Region).with("child.initial")
    }

    fn entry_point(entry_point: Never) -> Target<Self> {
        match entry_point {}
    }

    fn choice_parent(choice: &Never) -> Option<Composite> {
        match *choice {}
    }
}

impl StateNode<Child> for State {
    fn parent(&self) -> Option<Composite> {
        match self {
            Self::Leaf | Self::Side => Some(Composite::Region),
            Self::Idle | Self::Done => None,
        }
    }

    fn kind(&self) -> StateKind {
        match self {
            Self::Leaf | Self::Side | Self::Idle => StateKind::Simple,
            Self::Done => StateKind::Final,
        }
    }
}

impl CompositeNode<Child> for Composite {
    fn parent(self) -> Option<Self> {
        None
    }

    fn initial(self) -> Target<Child> {
        Target::state(State::Leaf)
    }

    fn history(self) -> Option<HistoryKind> {
        Some(HistoryKind::Shallow)
    }

    fn history_default(self) -> Option<Target<Child>> {
        Some(Target::state(State::Leaf))
    }
}

impl HistoryStore<Child> for History {
    fn record(&mut self, _composite: Composite, state: &State) {
        self.region = Some(*state);
    }

    fn take(&mut self, _composite: Composite) -> Option<State> {
        self.region.take()
    }
}

/// The behaviors without the suspension. A behavior of the trait calls its
/// function, and then it suspends.
impl Child {
    fn event(
        &mut self,
        state: &State,
        event: &Input,
        trace: &mut Trace,
    ) -> Result<Outcome<Self>, Error> {
        Ok(match state {
            State::Leaf => {
                trace.push("leaf.event");

                match event {
                    Input::Common | Input::Winner(Who::Leaf) => Handled,
                    Input::Conflict => {
                        Transition(Target::state(State::Side).with("child.conflict"))
                    }
                    Input::Step => Transition(Target::state(State::Side).with("child.step")),
                    Input::Finish => Transition(Target::state(State::Done).with("child.finish")),
                    Input::Stop => Transition(Target::terminate().with("child.stop")),
                    Input::Wait(_) => Defer,
                    Input::Boom => return Err(Error::Handler),
                    Input::Break => Transition(Target::state(State::Side).with("fail")),
                    Input::Winner(_) => Unhandled,
                }
            }
            State::Side => {
                trace.push("side.event");

                Unhandled
            }
            State::Idle => {
                trace.push("idle.event");

                Unhandled
            }
            State::Done => Unhandled,
        })
    }

    fn composite_event_outcome(event: &Input, trace: &mut Trace) -> Outcome<Self> {
        trace.push("region.event");

        match event {
            Input::Common | Input::Winner(Who::Region) => Handled,
            Input::Conflict => Transition(Target::state(State::Idle).with("region.conflict")),
            _ => Unhandled,
        }
    }

    fn entry(&mut self, state: &State, trace: &mut Trace) -> Result<(), Error> {
        match state {
            State::Leaf => {
                trace.push("leaf.entry");
                self.entered += 1;

                if self.fail_entry {
                    return Err(Error::Entry);
                }
            }
            State::Side => trace.push("side.entry"),
            State::Idle => trace.push("idle.entry"),
            State::Done => {}
        }

        Ok(())
    }

    fn exit(&mut self, state: &State, trace: &mut Trace) -> Result<(), Error> {
        match state {
            State::Leaf => {
                trace.push("leaf.exit");

                if self.fail_exit {
                    return Err(Error::Exit);
                }
            }
            State::Side => trace.push("side.exit"),
            State::Idle => trace.push("idle.exit"),
            State::Done => {}
        }

        Ok(())
    }

    fn completion(&mut self, state: &State, trace: &mut Trace) -> Result<Outcome<Self>, Error> {
        if self.fail_completion == Some(*state) {
            trace.push(match state {
                State::Leaf => "leaf.completion",
                _ => "side.completion",
            });

            return Err(Error::Completion);
        }

        if *state != State::Leaf || !(self.quick || self.stop_on_completion) {
            return Ok(Unhandled);
        }

        trace.push("leaf.completion");

        Ok(Transition(match self.stop_on_completion {
            true => Target::terminate().with("child.stop"),
            false => Target::state(State::Done).with("child.finish"),
        }))
    }

    fn recovery_target(&self, trace: &mut Trace) -> Option<Target<Self>> {
        if !self.recoverable {
            return None;
        }

        trace.push("child.recovery");

        if self.recover_to_terminate {
            return Some(Target::terminate());
        }

        Some(Target::state(match self.recover_to_done {
            true => State::Done,
            false => State::Idle,
        }))
    }
}

impl Behavior for Child {
    async fn state_event<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut State,
        event: &Input,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, Error> {
        let result = self.event(state, event, context);

        suspend().await;

        result
    }

    async fn composite_event<'ctx, 'data: 'ctx>(
        &mut self,
        _composite: Composite,
        event: &Input,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, Error> {
        let outcome = Self::composite_event_outcome(event, context);

        suspend().await;

        Ok(outcome)
    }

    async fn state_entry<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut State,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        let result = self.entry(state, context);

        suspend().await;

        result
    }

    async fn composite_entry<'ctx, 'data: 'ctx>(
        &mut self,
        _composite: Composite,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        context.push("region.entry");
        suspend().await;

        Ok(())
    }

    async fn state_exit<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut State,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        let result = self.exit(state, context);

        suspend().await;

        result
    }

    async fn composite_exit<'ctx, 'data: 'ctx>(
        &mut self,
        _composite: Composite,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        context.push("region.exit");
        suspend().await;

        Ok(())
    }

    async fn state_completion<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut State,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, Error> {
        let result = self.completion(state, context);

        suspend().await;

        result
    }

    async fn effect<'ctx, 'data: 'ctx>(
        &mut self,
        effect: &'static str,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        context.push(effect);
        suspend().await;

        match effect {
            "fail" => Err(Error::Effect),
            _ => Ok(()),
        }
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
        let target = self.recovery_target(context);

        suspend().await;

        target
    }
}
