//! Tests of a submachine state whose child has a submachine state of its own.
//!
//! ```plain
//! Top:  Frame (composite)
//!         Hosted (submachine state of Middle)
//! Middle: Nested (submachine state of Inner)
//! Inner:  Run
//! ```
//!
//! Every machine writes the name of each behavior to the context. An event
//! that goes down to `Inner` is wrapped once for each level.

mod inner;
mod middle;
mod scenarios;

use sotu::blocking::{Behavior, StateMachine, Uninitialized};
use sotu::prelude::*;
use sotu::submachine::blocking::{self, Binding};
use sotu::submachine::{DispatchFailure, Dispatched, EnterFailure, Entered, Entrance};
use sotu::{
    CompositeNode, Failure, HistoryKind, Probe, StateKind, StateNode, SubEvent, Submachine,
    Termination,
};

type Log = Vec<&'static str>;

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

    fn entry(_parent: &mut Top, context: &mut Log) -> Result<(), Error> {
        context.push("hosted.entry");

        Ok(())
    }

    fn exit(_parent: &mut Top, context: &mut Log) -> Result<(), Error> {
        context.push("hosted.exit");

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
    fn state_event(
        &mut self,
        state: &mut State,
        event: &Input,
        context: &mut Log,
    ) -> Result<Outcome<Self>, Error> {
        Ok(match state {
            State::Hosted(_) => {
                context.push("hosted.event");

                match event {
                    Input::Leave => Transition(Target::state(State::Idle).with("leave")),
                    Input::Down(_) => Unhandled,
                }
            }
            State::Idle => {
                context.push("idle.event");

                Unhandled
            }
        })
    }

    fn state_entry(&mut self, state: &mut State, context: &mut Log) -> Result<(), Error> {
        if matches!(state, State::Idle) {
            context.push("idle.entry");
        }

        Ok(())
    }

    fn composite_event(
        &mut self,
        _composite: Frame,
        _event: &Input,
        context: &mut Log,
    ) -> Result<Outcome<Self>, Error> {
        context.push("frame.event");

        Ok(Unhandled)
    }

    fn composite_entry(&mut self, _composite: Frame, context: &mut Log) -> Result<(), Error> {
        context.push("frame.entry");

        Ok(())
    }

    fn composite_exit(&mut self, _composite: Frame, context: &mut Log) -> Result<(), Error> {
        context.push("frame.exit");

        Ok(())
    }

    fn effect(&mut self, effect: &'static str, context: &mut Log) -> Result<(), Error> {
        context.push(effect);

        Ok(())
    }

    fn choice(&mut self, choice: Never, _context: &mut Log) -> Result<Target<Self>, Error> {
        match choice {}
    }

    fn recovery(&mut self, error: &Error, context: &mut Log) -> Option<Target<Self>> {
        if !self.recoverable {
            return None;
        }

        context.push("top.recovery");
        self.seen = Some(*error);

        Some(Target::state(State::Idle))
    }

    fn submachine_dispatch(
        &mut self,
        leaf: &mut Option<State>,
        history: &mut (),
        event: Input,
        context: &mut Log,
    ) -> Result<Dispatched<Self>, DispatchFailure<Self>> {
        match leaf {
            Some(State::Hosted(_)) => {
                blocking::dispatch::<Hosted, _>(self, leaf, history, event, context)
            }
            Some(State::Idle) | None => Ok(Dispatched::Unhandled(event)),
        }
    }

    fn submachine_enter(
        &mut self,
        entrance: Entrance<Self>,
        history: &mut (),
        context: &mut Log,
    ) -> Result<Entered<Self>, EnterFailure<Self>> {
        match entrance {
            Entrance::State(State::Hosted(_)) => {
                blocking::enter::<Hosted, _>(self, None, history, context)
            }
            Entrance::State(state @ State::Idle) => Ok(Entered::State(state)),
        }
    }

    fn submachine_exit(
        &mut self,
        leaf: &mut Option<State>,
        history: &mut (),
        context: &mut Log,
    ) -> Result<(), Error> {
        match leaf {
            Some(State::Hosted(_)) => blocking::exit::<Hosted, _>(self, leaf, history, context),
            Some(State::Idle) | None => Ok(()),
        }
    }

    fn submachine_completed(&self, state: &State) -> bool {
        match state {
            State::Hosted(leaf) => leaf
                .as_ref()
                .is_some_and(blocking::completed::<Hosted, Self>),
            State::Idle => false,
        }
    }
}

// MARK: Tests

/// Initializes `top` and returns it with the trace of the initial transition.
fn started_with(top: Top) -> (StateMachine<Top>, Log) {
    let mut trace = Vec::new();
    let machine = match Uninitialized::new(top).try_init(&mut trace) {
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
    let result = machine.handle(event, &mut trace);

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

    let ping_response = machine.handle(
        Input::Down(middle::Input::Down(inner::Input::Ping)),
        &mut ping,
    );
    let own_response = machine.handle(Input::Down(middle::Input::Own), &mut own);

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

// sotu[verify root.terminate]
#[test]
fn terminate_at_the_second_level_ends_the_root_without_any_exit_behavior() {
    let (mut machine, _) = started();
    let mut trace = Vec::new();

    let response = machine.handle(
        Input::Down(middle::Input::Down(inner::Input::Stop)),
        &mut trace,
    );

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
