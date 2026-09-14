//! Tests of the history targets.
//!
//! Each test asserts the complete trace of calls. A history target enters its
//! composite state, and the trace shows what the engine restores after that.

use std::vec;

use super::rig::{
    Answer, Call, Composite, Destination, Effect, Node, State, ToHistory, ToIdle,
};
use super::{init, started};
use crate::Response;

const IDLE: Node = Node::State(State::Idle);

// MARK: Never active

// uml[verify sm.pseudo.default-entry-fallback]
// sotu[verify am.default-history]
#[test]
fn initial_history_target_of_a_composite_state_that_never_exited_runs_its_initial_transition() {
    let (machine, trace) = init::<ToHistory>();

    assert_eq!(
        trace,
        vec![
            Call::Effect(Effect::Start),
            Call::CompositeEntry(Composite::Outer),
            Call::Effect(Effect::OuterInitial),
            Call::CompositeEntry(Composite::Inner),
            Call::Effect(Effect::InnerInitial),
            Call::StateEntry(State::Deep),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Deep));
}

// uml[verify sm.pseudo.default-entry-fallback]
// sotu[verify am.default-history]
#[test]
fn history_target_of_a_composite_state_that_never_exited_runs_its_initial_transition() {
    let (mut machine, mut trace) = started::<ToIdle>();

    let response = machine.handle(
        [(
            IDLE,
            Answer::Transition(Destination::History(Composite::Outer), Some(Effect::Taken)),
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
            Call::StateEvent(State::Idle),
            Call::StateExit(State::Idle),
            Call::Effect(Effect::Taken),
            Call::CompositeEntry(Composite::Outer),
            Call::Effect(Effect::OuterInitial),
            Call::CompositeEntry(Composite::Inner),
            Call::Effect(Effect::InnerInitial),
            Call::StateEntry(State::Deep),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Deep));
}
