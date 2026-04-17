//! Tests of the life of the wrapper after the initial transition: the rejection
//! of events, `reset` and `resume`.

use std::vec;
use std::vec::Vec;

use super::rig::{
    Answer, Call, Composite, Destination, Effect, Event, Node, Rig, Scenario, State, ToDeep,
};
use super::started;
use crate::blocking::StateMachine;
use crate::{Failure, Never, Rejection, Response, Termination};

const IDLE: Node = Node::State(State::Idle);
const DEEP: Node = Node::State(State::Deep);

// MARK: Rejection of events

/// An event that `Idle` and `Deep` would turn into a transition to `Beside` if
/// the machine were active.
const MOVE_TO_BESIDE: [(Node, Answer); 2] = [
    (
        IDLE,
        Answer::Transition(Destination::State(State::Beside), Some(Effect::Taken)),
    ),
    (
        DEEP,
        Answer::Transition(Destination::State(State::Beside), Some(Effect::Taken)),
    ),
];

/// Sends `MOVE_TO_BESIDE` to a machine that has ended and asserts that the
/// event comes back with the reason `Terminated`, that no function ran, and
/// that the machine is still in the same status.
fn assert_ended_machine_rejects_event<S: Scenario>(
    machine: &mut StateMachine<Rig<S, Never>>,
    trace: &mut Vec<Call>,
) {
    let trace_before = trace.clone();

    let result = machine.handle(MOVE_TO_BESIDE, trace);

    let Err(Failure::Rejected { event, reason }) = result else {
        panic!("expected a rejection, got {result:?}");
    };
    assert_eq!(event, Event::from(MOVE_TO_BESIDE));
    assert_eq!(reason, Rejection::Terminated);
    assert_eq!(*trace, trace_before);
    assert_eq!(machine.state(), None);
    assert!(!machine.is_poisoned());
}

// sotu[verify lifecycle.rejection]
#[test]
fn machine_that_completed_rejects_the_event_and_returns_it() {
    let (mut machine, mut trace) = started::<ToDeep>();

    let response = machine.handle(
        [(
            DEEP,
            Answer::Transition(Destination::State(State::Done), None),
        )],
        &mut trace,
    );
    assert!(matches!(response, Ok(Response::Terminated)), "{response:?}");
    assert!(
        matches!(machine.termination(), Some(Termination::Completed)),
        "{:?}",
        machine.termination()
    );

    assert_ended_machine_rejects_event(&mut machine, &mut trace);
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Deep),
            Call::StateExit(State::Deep),
            Call::CompositeExit(Composite::Inner),
            Call::CompositeExit(Composite::Outer),
        ]
    );
    assert!(
        matches!(machine.termination(), Some(Termination::Completed)),
        "{:?}",
        machine.termination()
    );
}

// sotu[verify lifecycle.rejection]
#[test]
fn machine_that_exited_rejects_the_event_and_returns_it() {
    let (mut machine, mut trace) = started::<ToDeep>();

    let response = machine.handle(
        [(DEEP, Answer::Transition(Destination::Exit, None))],
        &mut trace,
    );
    assert!(matches!(response, Ok(Response::Terminated)), "{response:?}");

    assert_ended_machine_rejects_event(&mut machine, &mut trace);
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Deep),
            Call::StateExit(State::Deep),
            Call::CompositeExit(Composite::Inner),
            Call::CompositeExit(Composite::Outer),
        ]
    );
    assert!(
        matches!(machine.termination(), Some(Termination::Exited(_))),
        "{:?}",
        machine.termination()
    );
}

// sotu[verify lifecycle.rejection]
#[test]
fn machine_that_terminated_rejects_the_event_and_returns_it() {
    let (mut machine, mut trace) = started::<ToDeep>();

    let response = machine.handle(
        [(DEEP, Answer::Transition(Destination::Terminate, None))],
        &mut trace,
    );
    assert!(matches!(response, Ok(Response::Terminated)), "{response:?}");

    assert_ended_machine_rejects_event(&mut machine, &mut trace);
    assert_eq!(trace, vec![Call::StateEvent(State::Deep)]);
    assert!(
        matches!(machine.termination(), Some(Termination::Terminated)),
        "{:?}",
        machine.termination()
    );
}
