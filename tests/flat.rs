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

const EVENTS: [Input; 7] = [
    Input::Dim,
    Input::Other,
    Input::Press,
    Input::Dim,
    Input::Other,
    Input::Press,
    Input::Press,
];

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

// MARK: Hand-written lamp

/// The machine that the macro is expected to generate for `lamp::Lamp`, written
/// by hand with the public items of the library.
mod hand_written {
    use super::*;

    pub(super) struct Lamp {
        pub(super) presses: u32,
        pub(super) log: Vec<&'static str>,
    }

    pub(super) enum State {
        Off,
        On,
    }

    impl Lamp {
        fn off(&mut self, event: &Input) -> Outcome<Self> {
            self.log.push("off");

            match event {
                Input::Press => {
                    self.presses += 1;

                    Transition(Target::state(State::On))
                }
                Input::Dim => Handled,
                Input::Other => Unhandled,
            }
        }

        fn on(event: &Input) -> Outcome<Self> {
            match event {
                Input::Press => Transition(Target::state(State::Off)),
                Input::Dim => Handled,
                Input::Other => Unhandled,
            }
        }
    }

    impl Machine for Lamp {
        type State = State;
        type CompositeState = Never;
        type Choice = Never;
        type SubmachineEntry = Never;
        type History = ();
        type Event = Input;
        type Context<'ctx, 'data: 'ctx> = ();
        type Effect = ();
        type Error = Never;
        type EntryPoint = Never;
        type ExitPoint = Never;

        fn initial() -> Target<Self> {
            Target::state(State::Off)
        }

        fn entry_point(entry_point: Never) -> Target<Self> {
            match entry_point {}
        }

        fn choice_parent(choice: &Never) -> Option<Never> {
            match *choice {}
        }
    }

    impl StateNode<Lamp> for State {
        fn parent(&self) -> Option<Never> {
            None
        }

        fn kind(&self) -> StateKind {
            StateKind::Simple
        }
    }

    impl Behavior for Lamp {
        fn state_event(
            &mut self,
            state: &mut State,
            event: &Input,
            _context: &mut (),
        ) -> Result<Outcome<Self>, Never> {
            match *state {
                State::Off => Ok(self.off(event)),
                State::On => Ok(Self::on(event)),
            }
        }

        fn composite_event(
            &mut self,
            composite: Never,
            _event: &Input,
            _context: &mut (),
        ) -> Result<Outcome<Self>, Never> {
            match composite {}
        }

        fn effect(&mut self, _effect: (), _context: &mut ()) -> Result<(), Never> {
            Ok(())
        }
    }

    pub(super) fn name(state: &State) -> &'static str {
        match state {
            State::Off => "Off",
            State::On => "On",
        }
    }
}

// uml[verify sm.trans.transition-triggers]
#[test]
fn generated_machine_has_the_traces_of_the_hand_written_machine() {
    let mut generated = lamp::Lamp::new().state_machine().init(&mut ());
    let mut by_hand = Uninitialized::new(hand_written::Lamp {
        presses: 0,
        log: Vec::new(),
    })
    .init(&mut ());

    let generated_trace = drive(&mut generated, &mut (), lamp::name, &EVENTS);
    let hand_written_trace = drive(&mut by_hand, &mut (), hand_written::name, &EVENTS);

    let expected: Trace = vec![
        ("Consumed", "Off"),
        ("Discarded", "Off"),
        ("Transitioned", "On"),
        ("Consumed", "On"),
        ("Discarded", "On"),
        ("Transitioned", "Off"),
        ("Transitioned", "On"),
    ];

    assert_eq!(generated_trace, expected);
    assert_eq!(hand_written_trace, expected);
    assert_eq!(generated.log, ["off", "off", "off", "off"]);
    assert_eq!(by_hand.log, generated.log);
    assert_eq!(by_hand.presses, generated.presses);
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
