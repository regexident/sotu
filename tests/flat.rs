//! Tests of the machines that `#[state_machine]` generates without hierarchy.
//!
//! The crate denies warnings, missing documentation and the default lints of
//! clippy. The generated code of each machine in this file has to pass them,
//! because a user crate can deny the same lints.

#![cfg(feature = "macros")]
#![deny(warnings, missing_docs, clippy::all)]

use sotu::blocking::{Behavior, StateMachine, Uninitialized};
use sotu::prelude::*;
use sotu::{StateKind, StateNode};

/// The events of the lamp machines.
#[derive(Copy, Clone)]
enum Input {
    Press,
    Dim,
    Other,
}

/// The response and the active state after each event, as the tests compare
/// them.
type Trace = Vec<(&'static str, &'static str)>;

/// Sends `events` to `machine` and returns the response and the state after
/// each one.
fn drive<M>(
    machine: &mut StateMachine<M>,
    context: &mut M::Context<'_, '_>,
    name: fn(&M::State) -> &'static str,
    events: &[Input],
) -> Trace
where
    M: Behavior<Event = Input, Error = Never>,
{
    let mut trace = Vec::new();

    for event in events {
        let response = match machine.handle(*event, context) {
            Ok(Response::Consumed) => "Consumed",
            Ok(Response::Transitioned) => "Transitioned",
            Ok(Response::Discarded) => "Discarded",
            Ok(Response::Deferred(_)) => "Deferred",
            Ok(Response::Terminated) => "Terminated",
            Err(_) => "Failed",
        };

        trace.push((response, machine.state().map_or("None", name)));
    }

    trace
}

// MARK: Generated lamp

mod lamp {
    use super::*;

    pub(super) struct Lamp {
        pub(super) presses: u32,
        pub(super) log: Vec<&'static str>,
    }

    impl Lamp {
        pub(super) const fn new() -> Self {
            Self {
                presses: 0,
                log: Vec::new(),
            }
        }
    }

    #[state_machine(initial = State::Off)]
    impl Lamp {
        #[state]
        fn off(&mut self, event: &Input) -> Outcome<Self> {
            self.log.push("off");

            match event {
                Input::Press => {
                    self.presses += 1;

                    Transition(State::On.into())
                }
                Input::Dim => Handled,
                Input::Other => Unhandled,
            }
        }

        #[state]
        fn on(event: &Input) -> Outcome<Self> {
            match event {
                Input::Press => Transition(State::Off.into()),
                Input::Dim => Handled,
                Input::Other => Unhandled,
            }
        }
    }

    pub(super) fn name(state: &State) -> &'static str {
        match state {
            State::Off => "Off",
            State::On => "On",
        }
    }
}

#[test]
fn init_enters_the_initial_state_without_calling_a_handler() {
    let machine = lamp::Lamp::new().state_machine().init(&mut ());

    assert_eq!(machine.state().map(lamp::name), Some("Off"));
    assert!(machine.log.is_empty());
    assert_eq!(machine.presses, 0);
}

#[test]
fn handler_with_a_mutable_receiver_changes_the_data_that_the_machine_keeps() {
    let mut machine = lamp::Lamp::new().state_machine().init(&mut ());

    drive(&mut machine, &mut (), lamp::name, &[Input::Press]);
    drive(&mut machine, &mut (), lamp::name, &[Input::Press]);
    drive(&mut machine, &mut (), lamp::name, &[Input::Press]);

    assert_eq!(machine.presses, 2);
    assert_eq!(machine.log, ["off", "off"]);
}

#[test]
fn handler_without_a_receiver_answers_the_event_it_receives() {
    let mut machine = lamp::Lamp::new().state_machine().init(&mut ());

    let trace = drive(
        &mut machine,
        &mut (),
        lamp::name,
        &[Input::Press, Input::Other, Input::Dim, Input::Press],
    );

    assert_eq!(
        trace,
        [
            ("Transitioned", "On"),
            ("Discarded", "On"),
            ("Consumed", "On"),
            ("Transitioned", "Off"),
        ]
    );
    // Only the first event reaches the handler of `Off`. The handler of `On`
    // answered the next three events, and it has no receiver, so it cannot log.
    assert_eq!(machine.log, ["off"]);
}

#[test]
fn machine_without_an_error_type_offers_init_and_reset_without_a_result() {
    let mut machine = lamp::Lamp::new().state_machine().init(&mut ());

    drive(&mut machine, &mut (), lamp::name, &[Input::Press]);

    assert_eq!(machine.state().map(lamp::name), Some("On"));

    // `reset` returns the unit value, and there is no `Result` to unwrap.
    let () = machine.reset(&mut ());

    assert_eq!(machine.state().map(lamp::name), Some("Off"));
}

// MARK: Simple states

// uml[verify sm.core.simple-state]
#[test]
fn generated_states_are_simple_states_in_the_top_region() {
    fn has_no_composite_state<M: Machine<CompositeState = Never>>() {}

    has_no_composite_state::<lamp::Lamp>();

    for state in [lamp::State::Off, lamp::State::On] {
        assert_eq!(state.kind(), StateKind::Simple);
        assert!(StateNode::<lamp::Lamp>::parent(&state).is_none());
    }
}

// MARK: Constant construction

const SPARE_LAMP: Uninitialized<lamp::Lamp> = lamp::Lamp::new().state_machine();

#[test]
fn state_machine_builds_the_uninitialized_machine_in_a_constant() {
    let machine = SPARE_LAMP.init(&mut ());

    assert_eq!(machine.state().map(lamp::name), Some("Off"));
}

// MARK: Handler signatures

mod shapes {
    use super::*;

    /// The events of the machine with one handler of each signature.
    #[derive(Copy, Clone, Eq, PartialEq, Debug)]
    pub(super) enum Step {
        Next,
        Add(u32),
    }

    pub(super) struct Shapes {
        pub(super) limit: u32,
        pub(super) total: u32,
        pub(super) writes: u32,
    }

    #[state_machine(initial = State::Bare)]
    impl Shapes {
        #[state]
        fn bare() -> Outcome<Self> {
            Transition(State::Reads.into())
        }

        #[state]
        fn reads(&self) -> Outcome<Self> {
            if self.limit > 0 {
                Transition(State::Writes.into())
            } else {
                Handled
            }
        }

        #[state]
        fn writes(&mut self) -> Outcome<Self> {
            self.writes += 1;

            Transition(State::EventOnly.into())
        }

        #[state]
        fn event_only(event: &Step) -> Outcome<Self> {
            match event {
                Step::Next => Transition(State::ReadsEvent.into()),
                Step::Add(_) => Handled,
            }
        }

        #[state]
        fn reads_event(&self, event: &Step) -> Outcome<Self> {
            match event {
                Step::Next if self.limit > 0 => Transition(State::WritesEvent.into()),
                _ => Handled,
            }
        }

        #[state]
        fn writes_event(&mut self, event: &Step) -> Outcome<Self> {
            match event {
                Step::Next => Transition(State::Bare.into()),
                Step::Add(amount) => {
                    self.total += amount;

                    Handled
                }
            }
        }
    }

    pub(super) fn name(state: &State) -> &'static str {
        match state {
            State::Bare => "Bare",
            State::Reads => "Reads",
            State::Writes => "Writes",
            State::EventOnly => "EventOnly",
            State::ReadsEvent => "ReadsEvent",
            State::WritesEvent => "WritesEvent",
        }
    }
}

#[test]
fn handlers_with_each_combination_of_receiver_and_event_receive_their_calls() {
    let mut machine = shapes::Shapes {
        limit: 2,
        total: 0,
        writes: 0,
    }
    .state_machine()
    .init(&mut ());
    let mut trace = Vec::new();

    for step in [
        shapes::Step::Next,
        shapes::Step::Next,
        shapes::Step::Next,
        shapes::Step::Next,
        shapes::Step::Next,
        shapes::Step::Add(5),
        shapes::Step::Add(3),
        shapes::Step::Next,
    ] {
        let response = machine.handle(step, &mut ());

        trace.push((
            matches!(response, Ok(Response::Transitioned)),
            machine.state().map_or("None", shapes::name),
        ));
    }

    // Each of the first five events leaves one state, which has a different
    // handler signature: no inputs, `&self`, `&mut self`, the event only, and
    // `&self` with the event. The two `Add` events reach the handler with
    // `&mut self` and the event, and the last event leaves it.
    assert_eq!(
        trace,
        [
            (true, "Reads"),
            (true, "Writes"),
            (true, "EventOnly"),
            (true, "ReadsEvent"),
            (true, "WritesEvent"),
            (false, "WritesEvent"),
            (false, "WritesEvent"),
            (true, "Bare"),
        ]
    );
    assert_eq!(machine.writes, 1);
    assert_eq!(machine.total, 8);
}

#[test]
fn handler_that_reads_the_machine_sees_its_data() {
    let mut machine = shapes::Shapes {
        limit: 0,
        total: 0,
        writes: 0,
    }
    .state_machine()
    .init(&mut ());

    let first = machine.handle(shapes::Step::Next, &mut ());
    let second = machine.handle(shapes::Step::Next, &mut ());

    assert!(matches!(first, Ok(Response::Transitioned)));
    assert!(matches!(second, Ok(Response::Consumed)));
    assert_eq!(machine.state().map(shapes::name), Some("Reads"));
    assert_eq!(machine.writes, 0);
}

// MARK: Generic machines

mod echo {
    use super::*;

    /// The event of a machine that is generic over the sound that it hears.
    pub(super) struct Sound<T>(pub(super) T);

    pub(super) struct Echo<'a, T: Copy> {
        pub(super) heard: &'a mut Vec<T>,
    }

    #[state_machine(initial = State::Listening)]
    impl<'a, T: Copy> Echo<'a, T> {
        #[state]
        fn listening(&mut self, event: &Sound<T>) -> Outcome<Self> {
            self.heard.push(event.0);

            Handled
        }
    }
}

#[test]
fn machine_with_a_lifetime_and_a_type_parameter_keeps_its_generics() {
    let mut heard = Vec::new();

    {
        let mut machine = echo::Echo { heard: &mut heard }
            .state_machine()
            .init(&mut ());

        let first = machine.handle(echo::Sound(3_u8), &mut ());
        let second = machine.handle(echo::Sound(4_u8), &mut ());

        assert!(matches!(first, Ok(Response::Consumed)));
        assert!(matches!(second, Ok(Response::Consumed)));
    }

    assert_eq!(heard, [3, 4]);
}
