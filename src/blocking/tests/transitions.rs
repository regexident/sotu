//! Tests of the exits, the effect and the entries of an external transition.
//!
//! Each test names the source state, the target and the active leaf of a row
//! of the boundary table, and asserts the complete trace of calls.

use std::vec;

use super::rig::{Answer, Call, Composite, Destination, Effect, Node, State, ToBeside, ToDeep};
use super::started;
use crate::Response;

const DEEP: Node = Node::State(State::Deep);
const INNER: Node = Node::Composite(Composite::Inner);
const OUTER: Node = Node::Composite(Composite::Outer);

/// The answer of a state that transitions to the leaf `state` with an effect.
const fn to(state: State) -> Answer {
    Answer::Transition(Destination::State(state), Some(Effect::Taken))
}

/// The answer of a state that transitions to the composite state `composite`
/// with an effect.
const fn to_composite(composite: Composite) -> Answer {
    Answer::Transition(Destination::Composite(composite), Some(Effect::Taken))
}

// MARK: Siblings

// uml[verify sm.trans.transition-directed-arc]
// uml[verify sm.trans.inside-compound-transition]
// uml[verify sm.trans.compound-transition-trace]
// uml[verify sm.trans.behavior-partial-order]
// uml[verify sm.trans.external-kind]
// uml[verify sm.trans.external-target-set]
// uml[verify sm.evt.execution-step-order]
// uml[verify sm.evt.exit-to-common-ancestor]
// uml[verify sm.evt.effect-at-common-ancestor]
// uml[verify sm.evt.enter-below-common-ancestor]
// uml[verify sm.entry.state-exit-behavior]
// uml[verify sm.entry.exit-behavior-last]
// uml[verify sm.entry.state-entry-behavior]
#[test]
fn siblings_exit_the_source_run_the_effect_and_enter_the_target() {
    let (mut machine, mut trace) = started::<ToDeep>();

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
            Call::Effect(Effect::Taken),
            Call::StateEntry(State::Beside),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Beside));
}

#[test]
fn transition_without_an_effect_calls_no_effect_function() {
    let (mut machine, mut trace) = started::<ToDeep>();

    let response = machine.handle(
        [(
            DEEP,
            Answer::Transition(Destination::State(State::Beside), None),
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
            Call::StateEvent(State::Deep),
            Call::StateExit(State::Deep),
            Call::StateEntry(State::Beside),
        ]
    );
}

// MARK: Self-transitions

#[test]
fn external_self_transition_of_a_simple_state_exits_and_enters_it_again() {
    let (mut machine, mut trace) = started::<ToDeep>();

    let response = machine.handle([(DEEP, to(State::Deep))], &mut trace);

    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Deep),
            Call::StateExit(State::Deep),
            Call::Effect(Effect::Taken),
            Call::StateEntry(State::Deep),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Deep));
}

// uml[verify sm.trans.external-group-transition]
// uml[verify sm.entry.composite-exit-order]
#[test]
fn external_self_transition_of_a_composite_state_exits_its_substate_and_enters_by_default() {
    let (mut machine, mut trace) = started::<ToBeside>();

    let response = machine.handle([(INNER, to_composite(Composite::Inner))], &mut trace);

    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Beside),
            Call::CompositeEvent(Composite::Inner),
            Call::StateExit(State::Beside),
            Call::CompositeExit(Composite::Inner),
            Call::Effect(Effect::Taken),
            Call::CompositeEntry(Composite::Inner),
            Call::Effect(Effect::InnerInitial),
            Call::StateEntry(State::Deep),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Deep));
}

// MARK: Target inside the source

// uml[verify sm.trans.external-target-set]
// uml[verify sm.trans.external-group-transition]
// uml[verify sm.entry.composite-exit-order]
#[test]
fn external_transition_into_a_substate_exits_and_enters_the_source_composite_state() {
    let (mut machine, mut trace) = started::<ToBeside>();

    let response = machine.handle([(OUTER, to(State::Deep))], &mut trace);

    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Beside),
            Call::CompositeEvent(Composite::Inner),
            Call::CompositeEvent(Composite::Outer),
            Call::StateExit(State::Beside),
            Call::CompositeExit(Composite::Inner),
            Call::CompositeExit(Composite::Outer),
            Call::Effect(Effect::Taken),
            Call::CompositeEntry(Composite::Outer),
            Call::CompositeEntry(Composite::Inner),
            Call::StateEntry(State::Deep),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Deep));
}

// MARK: Target contains the source

#[test]
fn transition_to_the_parent_exits_it_and_enters_it_by_default() {
    let (mut machine, mut trace) = started::<ToDeep>();

    let response = machine.handle([(DEEP, to_composite(Composite::Inner))], &mut trace);

    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Deep),
            Call::StateExit(State::Deep),
            Call::CompositeExit(Composite::Inner),
            Call::Effect(Effect::Taken),
            Call::CompositeEntry(Composite::Inner),
            Call::Effect(Effect::InnerInitial),
            Call::StateEntry(State::Deep),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Deep));
}

#[test]
fn transition_to_an_outer_ancestor_exits_every_state_below_it_and_enters_it_by_default() {
    let (mut machine, mut trace) = started::<ToBeside>();

    let response = machine.handle([(INNER, to_composite(Composite::Outer))], &mut trace);

    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Beside),
            Call::CompositeEvent(Composite::Inner),
            Call::StateExit(State::Beside),
            Call::CompositeExit(Composite::Inner),
            Call::CompositeExit(Composite::Outer),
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
