//! Tests of a machine that has a submachine state and does not implement the
//! functions of the engine for it.
//!
//! The functions have defaults for machines without submachine states. A debug
//! build asserts if the engine calls one. A release build treats the
//! submachine state as a state that has no child.

#[cfg(debug_assertions)]
use super::init;
#[cfg(not(debug_assertions))]
use super::started;
use crate::machine::ToDocked;
#[cfg(not(debug_assertions))]
use crate::machine::{Answer, Call, Destination, Effect, Node, State};
#[cfg(not(debug_assertions))]
use sotu::Response;
#[cfg(not(debug_assertions))]
use std::vec;

#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "a submachine state needs the function `submachine_enter`")]
fn entering_a_submachine_state_asserts_in_a_debug_build() {
    let _ = init::<ToDocked>();
}

#[cfg(not(debug_assertions))]
const DOCKED: Node = Node::State(State::Docked);

#[cfg(not(debug_assertions))]
#[test]
fn entering_a_submachine_state_makes_it_the_leaf_in_a_release_build() {
    let (machine, _) = started::<ToDocked>();

    assert_eq!(machine.state(), Some(&State::Docked));
    assert!(!machine.is_poisoned());
}

#[cfg(not(debug_assertions))]
#[test]
fn event_reaches_the_handler_of_a_submachine_state_in_a_release_build() {
    let (mut machine, mut trace) = started::<ToDocked>();

    let response = machine.handle([(DOCKED, Answer::Handled)], &mut trace);

    assert!(matches!(response, Ok(Response::Consumed)), "{response:?}");
    assert_eq!(trace, vec![Call::StateEvent(State::Docked)]);
    assert_eq!(machine.state(), Some(&State::Docked));
}

#[cfg(not(debug_assertions))]
#[test]
fn leaving_a_submachine_state_runs_no_exit_behavior_in_a_release_build() {
    let (mut machine, mut trace) = started::<ToDocked>();

    let response = machine.handle(
        [(
            DOCKED,
            Answer::Transition(Destination::State(State::Idle), Some(Effect::Taken)),
        )],
        &mut trace,
    );

    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Docked),
            Call::Effect(Effect::Taken),
            Call::StateEntry(State::Idle),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Idle));
}
