//! Tests of the drop sites of a submachine state, and of the resume and the
//! entry of a child through its field.
//!
//! ```plain
//! Top:    Hosted (submachine state of Middle), Resting
//! Middle: Nested (submachine state of Inner), Resting
//! Inner:  Run, Side
//! ```
//!
//! The machines are written by hand. Each state of the machines `Top` and
//! `Middle` that is a submachine state, and the state `Run`, holds a probe. The
//! probe writes its name to a log when it drops. The behaviors write to the same
//! log, so the log shows the order of the drops relative to the behaviors.

use core::cell::RefCell;
use std::vec::Vec;

use sotu::blocking::{Behavior, StateMachine, Uninitialized};
use sotu::prelude::*;
use sotu::submachine::blocking::{self, Binding};
use sotu::submachine::{DispatchFailure, Dispatched, EnterFailure, Entered, Entrance};
use sotu::{Failure, Probe, StateKind, StateNode, SubEvent, Submachine, Termination};

thread_local! {
    /// The behaviors and the drops of the current test, in order.
    static LOG: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
}

/// Writes `record` to the log.
fn note(record: &'static str) {
    LOG.with(|log| log.borrow_mut().push(record));
}

/// Returns the records of the log and empties it.
fn take_log() -> Vec<&'static str> {
    LOG.with(|log| log.take())
}

/// A value that writes `drop.<name>` to the log when it drops.
#[derive(Debug)]
struct Marker(&'static str);

impl Drop for Marker {
    fn drop(&mut self) {
        note(match self.0 {
            "inner" => "drop.inner",
            "middle" => "drop.middle",
            "top" => "drop.top",
            "stale" => "drop.stale",
            "stale inner" => "drop.stale_inner",
            other => panic!("the marker `{other}` has no record"),
        });
    }
}

// MARK: Inner

mod inner {
    use super::*;

    #[derive(Eq, PartialEq, Debug)]
    pub enum Input {
        Ping,
        Stop,
        /// `Run` goes to a new `Run`.
        Leave,
    }

    #[derive(Copy, Clone, Eq, PartialEq, Debug)]
    pub enum Error {
        Exit,
    }

    #[derive(Debug)]
    pub enum State {
        Run(Marker),
    }

    #[derive(Default, Debug)]
    pub struct Inner {
        /// The exit behavior of `Run` fails.
        pub fail_exit: bool,
    }

    impl Machine for Inner {
        type State = State;
        type CompositeState = Never;
        type Choice = Never;
        type SubmachineEntry = Never;
        type History = ();
        type Event = Input;
        type Context<'ctx, 'data: 'ctx> = ();
        type Effect = Never;
        type Error = Error;
        type EntryPoint = Never;
        type ExitPoint = Never;

        fn initial() -> Target<Self> {
            Target::state(State::Run(Marker("inner")))
        }

        fn entry_point(entry_point: Never) -> Target<Self> {
            match entry_point {}
        }

        fn choice_parent(choice: &Never) -> Option<Never> {
            match *choice {}
        }
    }

    impl StateNode<Inner> for State {
        fn parent(&self) -> Option<Never> {
            None
        }

        fn kind(&self) -> StateKind {
            StateKind::Simple
        }
    }

    impl Behavior for Inner {
        fn state_event(
            &mut self,
            _state: &mut State,
            event: &Input,
            _context: &mut (),
        ) -> Result<Outcome<Self>, Error> {
            note("run.event");

            Ok(match event {
                Input::Ping => Handled,
                Input::Stop => Transition(Target::terminate()),
                Input::Leave => Transition(Target::state(State::Run(Marker("inner")))),
            })
        }

        fn composite_event(
            &mut self,
            composite: Never,
            _event: &Input,
            _context: &mut (),
        ) -> Result<Outcome<Self>, Error> {
            match composite {}
        }

        fn state_exit(&mut self, _state: &mut State, _context: &mut ()) -> Result<(), Error> {
            note("run.exit");

            if self.fail_exit {
                return Err(Error::Exit);
            }

            Ok(())
        }

        fn effect(&mut self, effect: Never, _context: &mut ()) -> Result<(), Error> {
            match effect {}
        }

        fn choice(&mut self, choice: Never, _context: &mut ()) -> Result<Target<Self>, Error> {
            match choice {}
        }
    }
}

// MARK: Middle

mod middle {
    use super::*;

    #[derive(Eq, PartialEq, Debug)]
    pub enum Input {
        Down(inner::Input),
        /// `Resting` enters `Nested`.
        Open,
    }

    #[derive(Copy, Clone, Eq, PartialEq, Debug)]
    pub enum Error {
        Inner(inner::Error),
    }

    impl From<inner::Error> for Error {
        fn from(error: inner::Error) -> Self {
            Self::Inner(error)
        }
    }

    impl SubEvent<Input> for inner::Input {
        fn project(event: Input) -> Result<Self, Input> {
            match event {
                Input::Down(event) => Ok(event),
                event @ Input::Open => Err(event),
            }
        }

        fn embed(self) -> Input {
            Input::Down(self)
        }
    }

    #[derive(Debug)]
    pub enum State {
        Nested(Marker),
        Resting,
    }

    #[derive(Default, Debug)]
    pub struct Middle {
        pub inner: Submachine<inner::Inner>,
    }

    pub struct Nested;

    impl Binding<Middle> for Nested {
        type Child = inner::Inner;
        type Events = Probe;

        fn submachine(parent: &Middle) -> &Submachine<inner::Inner> {
            &parent.inner
        }

        fn submachine_mut(parent: &mut Middle) -> &mut Submachine<inner::Inner> {
            &mut parent.inner
        }

        fn context<'a, 'ctx, 'data: 'ctx>(context: &'a mut ()) -> &'a mut () {
            context
        }

        fn exit(_parent: &mut Middle, _context: &mut ()) -> Result<(), Error> {
            note("nested.exit");

            Ok(())
        }
    }

    impl Machine for Middle {
        type State = State;
        type CompositeState = Never;
        type Choice = Never;
        type SubmachineEntry = Never;
        type History = ();
        type Event = Input;
        type Context<'ctx, 'data: 'ctx> = ();
        type Effect = Never;
        type Error = Error;
        type EntryPoint = Never;
        type ExitPoint = Never;

        fn initial() -> Target<Self> {
            Target::state(State::Resting)
        }

        fn entry_point(entry_point: Never) -> Target<Self> {
            match entry_point {}
        }

        fn choice_parent(choice: &Never) -> Option<Never> {
            match *choice {}
        }

        fn discard_submachine(&mut self, state: &State) {
            if matches!(state, State::Nested(_)) {
                Submachine::discard(&mut self.inner);
            }
        }

        fn reset_submachines(&mut self) {
            Submachine::reset(&mut self.inner);
        }
    }

    impl StateNode<Middle> for State {
        fn parent(&self) -> Option<Never> {
            None
        }

        fn kind(&self) -> StateKind {
            match self {
                Self::Nested(_) => StateKind::Submachine,
                Self::Resting => StateKind::Simple,
            }
        }
    }

    impl Behavior for Middle {
        fn state_event(
            &mut self,
            state: &mut State,
            event: &Input,
            _context: &mut (),
        ) -> Result<Outcome<Self>, Error> {
            Ok(match (state, event) {
                (State::Resting, Input::Open) => {
                    Transition(Target::state(State::Nested(Marker("middle"))))
                }
                _ => Unhandled,
            })
        }

        fn composite_event(
            &mut self,
            composite: Never,
            _event: &Input,
            _context: &mut (),
        ) -> Result<Outcome<Self>, Error> {
            match composite {}
        }

        fn effect(&mut self, effect: Never, _context: &mut ()) -> Result<(), Error> {
            match effect {}
        }

        fn choice(&mut self, choice: Never, _context: &mut ()) -> Result<Target<Self>, Error> {
            match choice {}
        }

        fn submachine_dispatch(
            &mut self,
            state: &State,
            event: Input,
            context: &mut (),
        ) -> Result<Dispatched<Self>, DispatchFailure<Self>> {
            match state {
                State::Nested(_) => blocking::dispatch::<Nested, _>(self, event, context),
                State::Resting => Ok(Dispatched::Unhandled(event)),
            }
        }

        fn submachine_enter(
            &mut self,
            entrance: Entrance<Self>,
            context: &mut (),
        ) -> Result<Entered<Self>, EnterFailure<Self>> {
            match entrance {
                Entrance::State(state @ State::Nested(_)) => {
                    blocking::enter::<Nested, _>(self, state, None, context)
                }
                Entrance::State(state @ State::Resting) => Ok(Entered::State(state)),
            }
        }

        fn submachine_exit(&mut self, state: &State, context: &mut ()) -> Result<(), Error> {
            match state {
                State::Nested(_) => blocking::exit::<Nested, _>(self, context),
                State::Resting => Ok(()),
            }
        }

        fn submachine_completed(&self, state: &State) -> bool {
            match state {
                State::Nested(_) => blocking::completed::<Nested, Self>(self),
                State::Resting => false,
            }
        }
    }
}

// MARK: Top

#[derive(Eq, PartialEq, Debug)]
enum Input {
    Down(middle::Input),
    /// `Resting` enters `Hosted`.
    Enter,
    /// `Hosted` goes to the terminate pseudostate.
    Quit,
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
            event @ (Input::Enter | Input::Quit) => Err(event),
        }
    }

    fn embed(self) -> Input {
        Input::Down(self)
    }
}

#[derive(Debug)]
enum State {
    Hosted(Marker),
    Resting,
}

/// The data of the top machine. It owns the machine of its submachine state.
#[derive(Default, Debug)]
struct Top {
    middle: Submachine<middle::Middle>,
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

    fn context<'a, 'ctx, 'data: 'ctx>(context: &'a mut ()) -> &'a mut () {
        context
    }

    fn exit(_parent: &mut Top, _context: &mut ()) -> Result<(), Error> {
        note("hosted.exit");

        Ok(())
    }
}

impl Machine for Top {
    type State = State;
    type CompositeState = Never;
    type Choice = Never;
    type SubmachineEntry = Never;
    type History = ();
    type Event = Input;
    type Context<'ctx, 'data: 'ctx> = ();
    type Effect = Never;
    type Error = Error;
    type EntryPoint = Never;
    type ExitPoint = Never;

    fn initial() -> Target<Self> {
        Target::state(State::Hosted(Marker("top")))
    }

    fn entry_point(entry_point: Never) -> Target<Self> {
        match entry_point {}
    }

    fn choice_parent(choice: &Never) -> Option<Never> {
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
    fn parent(&self) -> Option<Never> {
        None
    }

    fn kind(&self) -> StateKind {
        match self {
            Self::Hosted(_) => StateKind::Submachine,
            Self::Resting => StateKind::Simple,
        }
    }
}

impl Behavior for Top {
    fn state_event(
        &mut self,
        state: &mut State,
        event: &Input,
        _context: &mut (),
    ) -> Result<Outcome<Self>, Error> {
        match (state, event) {
            (State::Hosted(_), Input::Quit) => {
                note("hosted.event");

                Ok(Transition(Target::terminate()))
            }
            (State::Hosted(_), _) => {
                note("hosted.event");

                Ok(Unhandled)
            }
            (State::Resting, Input::Enter) => {
                note("resting.event");

                Ok(Transition(Target::state(State::Hosted(Marker("top")))))
            }
            (State::Resting, _) => {
                note("resting.event");

                Ok(Unhandled)
            }
        }
    }

    fn state_entry(&mut self, state: &mut State, _context: &mut ()) -> Result<(), Error> {
        if matches!(state, State::Resting) {
            note("resting.entry");
        }

        Ok(())
    }

    fn state_exit(&mut self, state: &mut State, _context: &mut ()) -> Result<(), Error> {
        if matches!(state, State::Resting) {
            note("resting.exit");
        }

        Ok(())
    }

    fn composite_event(
        &mut self,
        composite: Never,
        _event: &Input,
        _context: &mut (),
    ) -> Result<Outcome<Self>, Error> {
        match composite {}
    }

    fn effect(&mut self, effect: Never, _context: &mut ()) -> Result<(), Error> {
        match effect {}
    }

    fn choice(&mut self, choice: Never, _context: &mut ()) -> Result<Target<Self>, Error> {
        match choice {}
    }

    fn recovery(&mut self, _error: &Error, _context: &mut ()) -> Option<Target<Self>> {
        note("top.recovery");

        Some(Target::state(State::Resting))
    }

    fn submachine_dispatch(
        &mut self,
        state: &State,
        event: Input,
        context: &mut (),
    ) -> Result<Dispatched<Self>, DispatchFailure<Self>> {
        match state {
            State::Hosted(_) => blocking::dispatch::<Hosted, _>(self, event, context),
            State::Resting => Ok(Dispatched::Unhandled(event)),
        }
    }

    fn submachine_enter(
        &mut self,
        entrance: Entrance<Self>,
        context: &mut (),
    ) -> Result<Entered<Self>, EnterFailure<Self>> {
        match entrance {
            Entrance::State(state @ State::Hosted(_)) => {
                blocking::enter::<Hosted, _>(self, state, None, context)
            }
            Entrance::State(state @ State::Resting) => Ok(Entered::State(state)),
        }
    }

    fn submachine_exit(&mut self, state: &State, context: &mut ()) -> Result<(), Error> {
        match state {
            State::Hosted(_) => blocking::exit::<Hosted, _>(self, context),
            State::Resting => Ok(()),
        }
    }

    fn submachine_completed(&self, state: &State) -> bool {
        match state {
            State::Hosted(_) => blocking::completed::<Hosted, Self>(self),
            State::Resting => false,
        }
    }
}

// MARK: Helpers

/// Returns a machine that ran its initial transition. The log is empty.
fn started() -> StateMachine<Top> {
    let mut machine = match Uninitialized::new(Top::default()).try_init(&mut ()) {
        Ok(machine) => machine,
        Err(failure) => panic!("the initial transition failed with {:?}", failure.error),
    };

    // The child of `Hosted` starts in `Resting`. The event opens the chain.
    let opened = machine.handle(Input::Down(middle::Input::Open), &mut ());

    assert!(matches!(opened, Ok(Response::Transitioned)), "{opened:?}");
    assert!(matches!(
        machine.middle.state(),
        Some(middle::State::Nested(Marker("middle")))
    ));
    assert!(matches!(
        machine.middle.inner.state(),
        Some(inner::State::Run(Marker("inner")))
    ));

    take_log();

    machine
}

/// Returns a machine that resumed in `Hosted`, with the whole chain of
/// configurations in the fields. The log is empty.
fn resumed_chain() -> StateMachine<Top> {
    let inner = Submachine::resume(inner::Inner::default(), inner::State::Run(Marker("inner")));
    let middle = Submachine::resume(
        middle::Middle { inner },
        middle::State::Nested(Marker("middle")),
    );
    let machine = Uninitialized::new(Top { middle }).resume(State::Hosted(Marker("top")));

    take_log();

    machine
}

fn ping() -> Input {
    Input::Down(middle::Input::Down(inner::Input::Ping))
}

// MARK: Recovery

// sotu[verify submachine.encapsulation]
// sotu[verify error.execution]
#[test]
fn a_child_that_fails_without_recovery_leaves_no_state_and_drops_innermost_first() {
    let mut machine = started();

    machine.middle.inner.fail_exit = true;

    let result = machine.handle(
        Input::Down(middle::Input::Down(inner::Input::Leave)),
        &mut (),
    );

    let failed = match result {
        Err(Failure::Execution(failed)) => failed,
        other => panic!("{other:?}"),
    };

    assert_eq!(
        failed.error,
        Error::Middle(middle::Error::Inner(inner::Error::Exit))
    );
    assert!(failed.recovered);
    // The recovery of the parent runs no exit behavior of `Nested` or `Hosted`.
    assert_eq!(
        take_log(),
        [
            "run.event",
            "run.exit",
            // The state that the transition would have entered drops too.
            "drop.inner",
            "drop.inner",
            "drop.middle",
            "top.recovery",
            "drop.top",
            "resting.entry",
        ]
    );
    assert!(matches!(machine.state(), Some(State::Resting)));
    assert!(machine.middle.state().is_none());
    assert!(machine.middle.inner.state().is_none());
}

// MARK: Termination

// sotu[verify submachine.encapsulation]
#[test]
fn a_termination_inside_the_nested_child_leaves_no_state_in_any_field() {
    let mut machine = started();

    let result = machine.handle(
        Input::Down(middle::Input::Down(inner::Input::Stop)),
        &mut (),
    );

    assert!(matches!(result, Ok(Response::Terminated)), "{result:?}");
    assert_eq!(
        take_log(),
        ["run.event", "drop.inner", "drop.middle", "drop.top"]
    );
    assert!(machine.state().is_none());
    assert!(machine.middle.state().is_none());
    assert!(machine.middle.inner.state().is_none());
    assert!(matches!(
        machine.termination(),
        Some(Termination::Terminated)
    ));
}

// sotu[verify submachine.encapsulation]
#[test]
fn a_termination_of_the_root_discards_the_nested_children_innermost_first_without_exit_behavior() {
    let mut machine = started();

    let result = machine.handle(Input::Quit, &mut ());

    assert!(matches!(result, Ok(Response::Terminated)), "{result:?}");
    assert_eq!(
        take_log(),
        ["hosted.event", "drop.inner", "drop.middle", "drop.top"]
    );
    assert!(machine.state().is_none());
    assert!(machine.middle.state().is_none());
    assert!(machine.middle.inner.state().is_none());
}

// MARK: Entry

// sotu[verify submachine.encapsulation]
#[test]
fn an_entry_clears_the_configuration_that_the_field_still_holds_before_it_enters_the_child() {
    let mut machine = Uninitialized::new(Top::default()).resume(State::Resting);

    // The field holds a configuration although its submachine state is not
    // active, as after a resume of the child alone.
    machine.middle = Submachine::resume(
        middle::Middle {
            inner: Submachine::resume(
                inner::Inner::default(),
                inner::State::Run(Marker("stale inner")),
            ),
        },
        middle::State::Nested(Marker("stale")),
    );
    take_log();

    let result = machine.handle(Input::Enter, &mut ());

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    // The stale leaves drop innermost first, and then the child runs its
    // initial transition, which enters `Resting`.
    assert_eq!(
        take_log(),
        [
            "resting.event",
            "resting.exit",
            "drop.stale_inner",
            "drop.stale"
        ]
    );
    assert!(matches!(
        machine.state(),
        Some(State::Hosted(Marker("top")))
    ));
    assert!(matches!(
        machine.middle.state(),
        Some(middle::State::Resting)
    ));
    assert!(machine.middle.inner.state().is_none());
}

// MARK: Resume

// sotu[verify submachine.encapsulation]
#[test]
fn a_resumed_parent_runs_its_child_in_the_configuration_of_the_field_without_a_behavior() {
    let mut machine = resumed_chain();

    assert_eq!(take_log(), Vec::<&str>::new());

    let result = machine.handle(ping(), &mut ());

    assert!(matches!(result, Ok(Response::Consumed)), "{result:?}");
    assert_eq!(take_log(), ["run.event"]);
}

// sotu[verify submachine.encapsulation]
#[test]
fn a_resumed_parent_whose_field_has_no_configuration_gives_the_event_to_its_own_handler() {
    let mut machine = Uninitialized::new(Top::default()).resume(State::Hosted(Marker("top")));

    assert!(machine.middle.state().is_none());

    let result = machine.handle(ping(), &mut ());

    assert!(matches!(result, Ok(Response::Discarded)), "{result:?}");
    assert_eq!(take_log(), ["hosted.event"]);
    assert!(matches!(
        machine.state(),
        Some(State::Hosted(Marker("top")))
    ));
}

// MARK: State argument of the operation `enter`

#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "the operation `enter` needs the state of its submachine state")]
fn entering_with_a_state_that_is_not_a_submachine_state_asserts_in_a_debug_build() {
    let mut top = Top::default();

    let _ = blocking::enter::<Hosted, _>(&mut top, State::Resting, None, &mut ());
}

#[cfg(not(debug_assertions))]
#[test]
fn entering_with_a_state_that_is_not_a_submachine_state_returns_it_in_a_release_build() {
    let mut top = Top::default();

    let entered = blocking::enter::<Hosted, _>(&mut top, State::Resting, None, &mut ());

    // The engine does not check the state in a release build. It enters the
    // child and returns the state as it is.
    assert!(matches!(entered, Ok(Entered::State(State::Resting))));
    assert!(matches!(top.middle.state(), Some(middle::State::Resting)));
}
