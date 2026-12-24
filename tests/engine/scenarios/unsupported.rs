//! Tests of a transition to a submachine state through an entry value, in a
//! machine that does not implement the function that enters it.
//!
//! A debug build asserts. A release build runs the exit behaviors and the
//! effect and then ends the machine.

use super::started;
#[cfg(not(debug_assertions))]
use crate::machine::Call;
use crate::machine::{Answer, Destination, Effect, Node, State, ToIdle};
#[cfg(not(debug_assertions))]
use sotu::{Response, Termination};
#[cfg(not(debug_assertions))]
use std::vec;

const SCRIPT: [(Node, Answer); 1] = [(
    Node::State(State::Idle),
    Answer::Transition(Destination::EntryPoint, Some(Effect::Taken)),
)];

#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "a submachine state needs the function `submachine_enter`")]
fn transition_asserts_in_a_debug_build() {
    let (mut machine, mut trace) = started::<ToIdle>();

    let _ = machine.handle(SCRIPT, &mut trace);
}

#[cfg(not(debug_assertions))]
#[test]
fn transition_ends_the_machine_in_a_release_build() {
    let (mut machine, mut trace) = started::<ToIdle>();

    let response = machine.handle(SCRIPT, &mut trace);

    assert!(matches!(response, Ok(Response::Terminated)), "{response:?}");
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Idle),
            Call::StateExit(State::Idle),
            Call::Effect(Effect::Taken),
        ]
    );
    assert_eq!(machine.state(), None);
    assert!(!machine.is_poisoned());
    assert!(matches!(
        machine.termination(),
        Some(Termination::Terminated)
    ));
}
