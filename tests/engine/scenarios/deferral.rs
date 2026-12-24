//! Tests of the events that a state defers.

use std::vec;

use super::started;
use crate::machine::{Answer, Call, Composite, Destination, Event, Node, State, ToDeep, ToIdle};
use sotu::Response;

const IDLE: Node = Node::State(State::Idle);
const DEEP: Node = Node::State(State::Deep);
const BESIDE: Node = Node::State(State::Beside);
const INNER: Node = Node::Composite(Composite::Inner);
const OUTER: Node = Node::Composite(Composite::Outer);

/// The answer of a state that transitions to the leaf `state`.
const fn to(state: State) -> Answer {
    Answer::Transition(Destination::State(state), None)
}

// MARK: Priority of the answers

// sotu[verify vp.deferred-storage]
// uml[verify sm.evt.discard-unmatched-event]
#[test]
fn deferring_leaf_returns_the_event_and_hides_the_transition_of_a_containing_state() {
    let (mut machine, mut trace) = started::<ToDeep>();
    // `Inner` would exit the leaf, but it has a lower priority.
    let script = [(DEEP, Answer::Defer), (INNER, to(State::Idle))];

    let response = machine.handle(script, &mut trace);

    let Ok(Response::Deferred(event)) = response else {
        panic!("expected a deferred event, got {response:?}");
    };
    assert_eq!(event, Event::from(script));
    assert_eq!(trace, vec![Call::StateEvent(State::Deep)]);
    assert_eq!(machine.state(), Some(&State::Deep));
}

// uml[verify sm.evt.discard-unmatched-event]
#[test]
fn deferring_composite_state_returns_the_event_and_hides_the_transition_of_its_container() {
    let (mut machine, mut trace) = started::<ToDeep>();
    // The leaf has no enabled transition, and `Outer` has a lower priority than
    // `Inner`.
    let script = [(INNER, Answer::Defer), (OUTER, to(State::Idle))];

    let response = machine.handle(script, &mut trace);

    let Ok(Response::Deferred(event)) = response else {
        panic!("expected a deferred event, got {response:?}");
    };
    assert_eq!(event, Event::from(script));
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Deep),
            Call::CompositeEvent(Composite::Inner),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Deep));
}

#[test]
fn transition_of_the_leaf_wins_over_the_deferral_of_a_containing_state() {
    let (mut machine, mut trace) = started::<ToDeep>();
    let script = [(DEEP, to(State::Beside)), (INNER, Answer::Defer)];

    let response = machine.handle(script, &mut trace);

    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Deep),
            Call::StateExit(State::Deep),
            Call::StateEntry(State::Beside),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Beside));
}

#[test]
fn handled_by_the_leaf_wins_over_the_deferral_of_a_containing_state() {
    let (mut machine, mut trace) = started::<ToDeep>();
    let script = [(DEEP, Answer::Handled), (INNER, Answer::Defer)];

    let response = machine.handle(script, &mut trace);

    assert!(matches!(response, Ok(Response::Consumed)), "{response:?}");
    assert_eq!(trace, vec![Call::StateEvent(State::Deep)]);
    assert_eq!(machine.state(), Some(&State::Deep));
}

// uml[verify sm.evt.discard-unmatched-event]
#[test]
fn deferring_leaf_in_the_top_region_returns_the_event() {
    let (mut machine, mut trace) = started::<ToIdle>();
    let script = [(IDLE, Answer::Defer)];

    let response = machine.handle(script, &mut trace);

    let Ok(Response::Deferred(event)) = response else {
        panic!("expected a deferred event, got {response:?}");
    };
    assert_eq!(event, Event::from(script));
    assert_eq!(trace, vec![Call::StateEvent(State::Idle)]);
    assert_eq!(machine.state(), Some(&State::Idle));
}

// MARK: Recall by the caller

/// The event that `Deep` and `Beside` defer and that `Idle` handles.
const REQUEST: [(Node, Answer); 3] = [
    (DEEP, Answer::Defer),
    (BESIDE, Answer::Defer),
    (IDLE, Answer::Handled),
];

// sotu[verify vp.deferred-storage]
// uml[verify sm.evt.deferred-triggers]
#[test]
fn event_that_two_states_defer_is_consumed_when_the_caller_sends_it_to_a_state_that_handles_it() {
    let (mut machine, mut trace) = started::<ToDeep>();

    // `Deep` defers the event, and the caller keeps it.
    let response = machine.handle(REQUEST, &mut trace);

    let Ok(Response::Deferred(stored)) = response else {
        panic!("expected a deferred event, got {response:?}");
    };
    assert_eq!(stored, Event::from(REQUEST));
    assert_eq!(trace, vec![Call::StateEvent(State::Deep)]);
    assert_eq!(machine.state(), Some(&State::Deep));
    trace.clear();

    // A transition to `Beside` is the signal to send the event again.
    let response = machine.handle([(DEEP, to(State::Beside))], &mut trace);

    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Deep),
            Call::StateExit(State::Deep),
            Call::StateEntry(State::Beside),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Beside));
    trace.clear();

    // `Beside` defers the event too, so the caller keeps it again.
    let response = machine.handle(stored, &mut trace);

    let Ok(Response::Deferred(stored)) = response else {
        panic!("expected a deferred event, got {response:?}");
    };
    assert_eq!(stored, Event::from(REQUEST));
    assert_eq!(trace, vec![Call::StateEvent(State::Beside)]);
    assert_eq!(machine.state(), Some(&State::Beside));
    trace.clear();

    // A transition to `Idle` is the next signal.
    let response = machine.handle([(BESIDE, to(State::Idle))], &mut trace);

    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Beside),
            Call::StateExit(State::Beside),
            Call::CompositeExit(Composite::Inner),
            Call::CompositeExit(Composite::Outer),
            Call::StateEntry(State::Idle),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Idle));
    trace.clear();

    // `Idle` handles the event that the caller stored.
    let response = machine.handle(stored, &mut trace);

    assert!(matches!(response, Ok(Response::Consumed)), "{response:?}");
    assert_eq!(trace, vec![Call::StateEvent(State::Idle)]);
    assert_eq!(machine.state(), Some(&State::Idle));
}
