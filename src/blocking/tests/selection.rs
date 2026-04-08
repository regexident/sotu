//! Tests of the selection of the state that answers an event.

use std::vec;

use super::rig::{Answer, Call, Composite, Destination, Event, Node, State, ToDeep, ToIdle};
use super::started;
use crate::Response;

const DEEP: Node = Node::State(State::Deep);
const INNER: Node = Node::Composite(Composite::Inner);
const OUTER: Node = Node::Composite(Composite::Outer);

/// The answer of a state that transitions to the leaf `state`.
const fn to(state: State) -> Answer {
    Answer::Transition(Destination::State(state), None)
}

// MARK: Order of the handlers

// sotu[verify vp.selection]
// uml[verify sm.evt.greedy-traversal]
// uml[verify sm.evt.selection-set]
// uml[verify sm.evt.selection-conditions]
// uml[verify sm.evt.one-enabled-transition-fires]
// uml[verify sm.evt.conflict-definition]
// uml[verify sm.evt.priority-partial-order]
// uml[verify sm.evt.priority-by-source-state]
// uml[verify sm.evt.priority-comparison]
#[test]
fn transition_of_the_leaf_wins_and_no_containing_handler_is_called() {
    let (mut machine, mut trace) = started::<ToDeep>();
    let event = [
        (DEEP, to(State::Beside)),
        (INNER, to(State::Idle)),
        (OUTER, Answer::Handled),
    ];

    let response = machine.handle(event, &mut trace);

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

// uml[verify sm.evt.greedy-traversal]
// uml[verify sm.evt.discard-unmatched-event]
// uml[verify sm.trans.transition-triggers]
// uml[verify sm.trans.transition-guard]
#[test]
fn state_that_leaves_the_event_unhandled_passes_it_to_each_containing_state() {
    let (mut machine, mut trace) = started::<ToDeep>();
    // The leaf and `Inner` have no enabled transition for this event.
    let event = [(OUTER, to(State::Idle))];

    let response = machine.handle(event, &mut trace);

    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Deep),
            Call::CompositeEvent(Composite::Inner),
            Call::CompositeEvent(Composite::Outer),
            Call::StateExit(State::Deep),
            Call::CompositeExit(Composite::Inner),
            Call::CompositeExit(Composite::Outer),
            Call::StateEntry(State::Idle),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Idle));
}

// MARK: Internal transitions

// sotu[verify am.entry-behavior]
// uml[verify sm.trans.internal-kind]
// uml[verify sm.meta.internal-self-loop]
#[test]
fn handled_by_the_leaf_runs_no_exit_or_entry_behavior() {
    let (mut machine, mut trace) = started::<ToDeep>();
    let event = [(DEEP, Answer::Handled), (INNER, to(State::Idle))];

    let response = machine.handle(event, &mut trace);

    assert!(matches!(response, Ok(Response::Consumed)), "{response:?}");
    assert_eq!(trace, vec![Call::StateEvent(State::Deep)]);
    assert_eq!(machine.state(), Some(&State::Deep));
}

// uml[verify sm.trans.internal-kind]
// uml[verify sm.meta.internal-self-loop]
// uml[verify sm.evt.internal-transition-conflicts]
#[test]
fn handled_by_a_composite_state_keeps_the_nested_leaf_and_runs_no_exit_or_entry_behavior() {
    let (mut machine, mut trace) = started::<ToDeep>();
    // The transition of `Outer` would exit `Inner` and has a lower priority.
    let event = [(INNER, Answer::Handled), (OUTER, to(State::Idle))];

    let response = machine.handle(event, &mut trace);

    assert!(matches!(response, Ok(Response::Consumed)), "{response:?}");
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Deep),
            Call::CompositeEvent(Composite::Inner),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Deep));
}

// MARK: Discard

// uml[verify sm.evt.discard-unmatched-event]
#[test]
fn event_that_no_active_state_answers_is_discarded_and_the_configuration_stays() {
    let (mut machine, mut trace) = started::<ToDeep>();
    // The states that answer are not active.
    let event = [
        (Node::State(State::Idle), Answer::Handled),
        (Node::State(State::Beside), to(State::Idle)),
        (Node::Composite(Composite::Side), Answer::Handled),
    ];

    let response = machine.handle(event, &mut trace);

    assert!(matches!(response, Ok(Response::Discarded)), "{response:?}");
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Deep),
            Call::CompositeEvent(Composite::Inner),
            Call::CompositeEvent(Composite::Outer),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Deep));
}

#[test]
fn leaf_in_the_top_region_has_no_containing_handler_to_call() {
    let (mut machine, mut trace) = started::<ToIdle>();
    let event = [(Node::Composite(Composite::Outer), Answer::Handled)];

    let response = machine.handle(event, &mut trace);

    assert!(matches!(response, Ok(Response::Discarded)), "{response:?}");
    assert_eq!(trace, vec![Call::StateEvent(State::Idle)]);
    assert_eq!(machine.state(), Some(&State::Idle));
}

// MARK: Deferral

const DEFER: [(Node, Answer); 2] = [(DEEP, Answer::Defer), (INNER, to(State::Idle))];

#[test]
fn deferred_event_returns_to_the_caller_and_runs_no_behavior() {
    let (mut machine, mut trace) = started::<ToDeep>();

    let response = machine.handle(DEFER, &mut trace);

    let Ok(Response::Deferred(event)) = response else {
        panic!("expected a deferred event, got {response:?}");
    };
    assert_eq!(event, Event::from(DEFER));
    assert_eq!(trace, vec![Call::StateEvent(State::Deep)]);
    assert_eq!(machine.state(), Some(&State::Deep));
}
