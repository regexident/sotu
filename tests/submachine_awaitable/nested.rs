//! Tests of an awaitable submachine state whose child has a submachine state of
//! its own.
//!
//! ```plain
//! Top:  Frame (composite)
//!         Hosted (submachine state of Middle)
//! Middle: Nested (submachine state of Inner)
//! Inner:  Run
//! ```
//!
//! `Top` is awaitable. The module `levels` that surrounds this module holds
//! `Middle` and `Inner`, either as the blocking machines of the blocking
//! fixture or as awaitable machines whose behaviors suspend. The tests have the
//! same expected traces in both cases. The tests of the blocking fixture show
//! the same scenarios for a blocking `Top`.

use sotu::awaitable::{Behavior, StateMachine, Uninitialized};
use sotu::prelude::*;
use sotu::submachine::awaitable::{self, Binding};
use sotu::submachine::{DispatchFailure, Dispatched, EnterFailure, Entered, Entrance};
use sotu::{
    CompositeNode, Failure, HistoryKind, Probe, StateKind, StateNode, SubEvent, Submachine,
    Termination,
};

use super::levels::{Log, inner, middle};
use crate::pending::{block_on, suspend};

/// The scenarios are the file of the blocking fixture.
#[path = "../submachine/nested/scenarios.rs"]
mod scenarios;

// MARK: Top

#[derive(Eq, PartialEq, Debug)]
enum Input {
    Down(middle::Input),
    /// `Hosted` goes to `Idle`.
    Leave,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
enum Error {
    Middle(middle::Error),
}

impl From<middle::Error> for Error {
    fn from(error: middle::Error) -> Self {
        Self::Middle(error)
    }
}

impl SubEvent<Input> for middle::Input {
    fn project(event: Input) -> Result<Self, Input> {
        match event {
            Input::Down(event) => Ok(event),
            event @ Input::Leave => Err(event),
        }
    }

    fn embed(self) -> Input {
        Input::Down(self)
    }
}

#[derive(Clone, Eq, PartialEq, Debug)]
enum State {
    Hosted(Option<middle::State>),
    Idle,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
enum Frame {
    Frame,
}

/// The data of the top machine. It owns the machine of its submachine state.
#[derive(Default)]
struct Top {
    middle: Submachine<middle::Middle>,
    /// The machine has a recovery function that enters `Idle`.
    recoverable: bool,
    /// The error that the recovery function received.
    seen: Option<Error>,
}

struct Hosted;

impl Binding<Top> for Hosted {
    type Child = middle::Middle;
    type Events = Probe;

    fn submachine(parent: &Top) -> &Submachine<middle::Middle> {
        &parent.middle
    }

    fn submachine_mut(parent: &mut Top) -> &mut Submachine<middle::Middle> {
        &mut parent.middle
    }

    fn context<'a, 'ctx, 'data: 'ctx>(context: &'a mut Log) -> &'a mut Log {
        context
    }

    fn state(leaf: middle::State) -> State {
        State::Hosted(Some(leaf))
    }

    fn leaf(state: State) -> Option<middle::State> {
        match state {
            State::Hosted(leaf) => leaf,
            State::Idle => None,
        }
    }

    async fn entry<'ctx, 'data: 'ctx>(
        _parent: &mut Top,
        context: &mut <Top as Machine>::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        context.push("hosted.entry");
        suspend().await;

        Ok(())
    }

    async fn exit<'ctx, 'data: 'ctx>(
        _parent: &mut Top,
        context: &mut <Top as Machine>::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        context.push("hosted.exit");
        suspend().await;

        Ok(())
    }
}

impl Machine for Top {
    type State = State;
    type CompositeState = Frame;
    type Choice = Never;
    type SubmachineEntry = Never;
    type History = ();
    type Event = Input;
    type Context<'ctx, 'data: 'ctx> = Log;
    type Effect = &'static str;
    type Error = Error;
    type EntryPoint = Never;
    type ExitPoint = Never;

    fn initial() -> Target<Self> {
        Target::state(State::Hosted(None))
    }

    fn entry_point(entry_point: Never) -> Target<Self> {
        match entry_point {}
    }

    fn choice_parent(choice: &Never) -> Option<Frame> {
        match *choice {}
    }

    fn discard_submachine(&mut self, state: &State) {
        if matches!(state, State::Hosted(_)) {
            Submachine::discard(&mut self.middle);
        }
    }

    fn reset_submachines(&mut self) {
        Submachine::reset(&mut self.middle);
    }
}

impl StateNode<Top> for State {
    fn parent(&self) -> Option<Frame> {
        match self {
            Self::Hosted(_) => Some(Frame::Frame),
            Self::Idle => None,
        }
    }

    fn kind(&self) -> StateKind {
        match self {
            Self::Hosted(_) => StateKind::Submachine,
            Self::Idle => StateKind::Simple,
        }
    }
}

impl CompositeNode<Top> for Frame {
    fn parent(self) -> Option<Self> {
        None
    }

    fn initial(self) -> Target<Top> {
        Target::state(State::Hosted(None))
    }

    fn history(self) -> Option<HistoryKind> {
        None
    }

    fn history_default(self) -> Option<Target<Top>> {
        None
    }
}

impl Behavior for Top {
    async fn state_event<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut State,
        event: &Input,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, Error> {
        match state {
            State::Hosted(_) => {
                context.push("hosted.event");
                suspend().await;

                Ok(match event {
                    Input::Leave => Transition(Target::state(State::Idle).with("leave")),
                    Input::Down(_) => Unhandled,
                })
            }
            State::Idle => {
                context.push("idle.event");
                suspend().await;

                Ok(Unhandled)
            }
        }
    }

    async fn state_entry<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut State,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        if matches!(state, State::Idle) {
            context.push("idle.entry");
            suspend().await;
        }

        Ok(())
    }

    async fn composite_event<'ctx, 'data: 'ctx>(
        &mut self,
        _composite: Frame,
        _event: &Input,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, Error> {
        context.push("frame.event");
        suspend().await;

        Ok(Unhandled)
    }

    async fn composite_entry<'ctx, 'data: 'ctx>(
        &mut self,
        _composite: Frame,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        context.push("frame.entry");
        suspend().await;

        Ok(())
    }

    async fn composite_exit<'ctx, 'data: 'ctx>(
        &mut self,
        _composite: Frame,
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

        context.push("top.recovery");
        suspend().await;
        self.seen = Some(*error);

        Some(Target::state(State::Idle))
    }

    async fn submachine_dispatch<'ctx, 'data: 'ctx>(
        &mut self,
        leaf: &mut Option<State>,
        history: &mut (),
        event: Input,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Dispatched<Self>, DispatchFailure<Self>> {
        match leaf {
            Some(State::Hosted(_)) => {
                awaitable::dispatch::<Hosted, _, _>(self, leaf, history, event, context).await
            }
            Some(State::Idle) | None => Ok(Dispatched::Unhandled(event)),
        }
    }

    async fn submachine_enter<'ctx, 'data: 'ctx>(
        &mut self,
        entrance: Entrance<Self>,
        history: &mut (),
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Entered<Self>, EnterFailure<Self>> {
        match entrance {
            Entrance::State(State::Hosted(_)) => {
                awaitable::enter::<Hosted, _, _>(self, None, history, context).await
            }
            Entrance::State(state @ State::Idle) => Ok(Entered::State(state)),
        }
    }

    async fn submachine_exit<'ctx, 'data: 'ctx>(
        &mut self,
        leaf: &mut Option<State>,
        history: &mut (),
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        match leaf {
            Some(State::Hosted(_)) => {
                awaitable::exit::<Hosted, _, _>(self, leaf, history, context).await
            }
            Some(State::Idle) | None => Ok(()),
        }
    }

    fn submachine_completed(&self, state: &State) -> bool {
        match state {
            State::Hosted(leaf) => leaf
                .as_ref()
                .is_some_and(awaitable::completed::<Hosted, Self>),
            State::Idle => false,
        }
    }
}

// MARK: Tests

/// Initializes `top` and returns it with the trace of the initial transition.
fn started_with(top: Top) -> (StateMachine<Top>, Log) {
    let mut trace = Vec::new();
    let machine = match block_on(Uninitialized::new(top).try_init(&mut trace)) {
        Ok(machine) => machine,
        Err(failure) => panic!("the initial transition failed with {:?}", failure.error),
    };

    (machine, trace)
}

fn started() -> (StateMachine<Top>, Log) {
    started_with(Top::default())
}

/// Sends `event` to `machine` and returns the result with the trace of the
/// step.
fn send(
    machine: &mut StateMachine<Top>,
    event: Input,
) -> (Result<Response<Top>, Failure<Top>>, Log) {
    let mut trace = Vec::new();
    let result = block_on(machine.handle(event, &mut trace));

    (result, trace)
}

#[test]
fn entering_the_outer_submachine_state_enters_each_level_in_order() {
    let (machine, trace) = started();

    assert_eq!(
        trace,
        ["frame.entry", "hosted.entry", "nested.entry", "run.entry"]
    );
    assert_eq!(
        machine.state(),
        Some(&State::Hosted(Some(middle::State::Nested(Some(
            inner::State::Run
        )))))
    );
}

#[test]
fn an_event_goes_down_through_each_level_and_comes_back_up_if_nothing_handles_it() {
    let (mut machine, _) = started();
    let mut ping = Vec::new();
    let mut own = Vec::new();

    let ping_response = block_on(machine.handle(
        Input::Down(middle::Input::Down(inner::Input::Ping)),
        &mut ping,
    ));
    let own_response = block_on(machine.handle(Input::Down(middle::Input::Own), &mut own));

    assert!(
        matches!(ping_response, Ok(Response::Consumed)),
        "{ping_response:?}"
    );
    assert_eq!(ping, ["run.event"]);
    // `Inner` does not see `Own`, so the submachine state of `Middle` handles it.
    assert!(
        matches!(own_response, Ok(Response::Consumed)),
        "{own_response:?}"
    );
    assert_eq!(own, ["middle.event"]);
}

#[test]
fn terminate_at_the_second_level_ends_the_root_without_any_exit_behavior() {
    let (mut machine, _) = started();
    let mut trace = Vec::new();

    let response = block_on(machine.handle(
        Input::Down(middle::Input::Down(inner::Input::Stop)),
        &mut trace,
    ));

    assert!(matches!(response, Ok(Response::Terminated)), "{response:?}");
    // No exit behavior of `Inner`, `Middle` or `Top` runs.
    assert_eq!(trace, ["run.event", "inner.stop"]);
    assert_eq!(machine.state(), None);
    assert!(!machine.is_poisoned());
    assert!(matches!(
        machine.termination(),
        Some(Termination::Terminated)
    ));
}
