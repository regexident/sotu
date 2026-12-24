//! Tests of the local transitions that a composite state answers with a target
//! that it properly contains.
//!
//! Each test asserts the complete trace of calls. The traces show that the
//! exit behavior and the entry behavior of the answering composite state do
//! not run.

use std::vec;

use super::started;
use crate::machine::{
    Answer, Call, Composite, Destination, Effect, Node, State, ToBeside, ToDeep, ToShallow,
};
use sotu::Response;

const INNER: Node = Node::Composite(Composite::Inner);
const OUTER: Node = Node::Composite(Composite::Outer);

/// The answer of a composite state that takes a local transition to the leaf
/// `state` with an effect.
const fn local_to(state: State) -> Answer {
    Answer::LocalTransition(Destination::State(state), Some(Effect::Taken))
}

// uml[verify sm.trans.local-kind]
// uml[verify sm.trans.local-group-transition]
#[test]
fn local_transition_to_a_sibling_leaf_exits_and_enters_only_the_leaves() {
    let (mut machine, mut trace) = started::<ToDeep>();

    let response = machine.handle([(INNER, local_to(State::Beside))], &mut trace);

    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Deep),
            Call::CompositeEvent(Composite::Inner),
            Call::StateExit(State::Deep),
            Call::Effect(Effect::Taken),
            Call::StateEntry(State::Beside),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Beside));
}

// uml[verify sm.trans.local-kind]
#[test]
fn external_transition_with_the_same_source_and_target_also_runs_the_behaviors_of_the_composite() {
    let (mut local_machine, mut local_trace) = started::<ToDeep>();
    let (mut external_machine, mut external_trace) = started::<ToDeep>();

    let local = local_machine.handle([(INNER, local_to(State::Beside))], &mut local_trace);
    let external = external_machine.handle(
        [(
            INNER,
            Answer::Transition(Destination::State(State::Beside), Some(Effect::Taken)),
        )],
        &mut external_trace,
    );

    assert!(matches!(local, Ok(Response::Transitioned)), "{local:?}");
    assert!(
        matches!(external, Ok(Response::Transitioned)),
        "{external:?}"
    );
    assert_eq!(
        local_trace,
        vec![
            Call::StateEvent(State::Deep),
            Call::CompositeEvent(Composite::Inner),
            Call::StateExit(State::Deep),
            Call::Effect(Effect::Taken),
            Call::StateEntry(State::Beside),
        ]
    );
    assert_eq!(
        external_trace,
        vec![
            Call::StateEvent(State::Deep),
            Call::CompositeEvent(Composite::Inner),
            Call::StateExit(State::Deep),
            Call::CompositeExit(Composite::Inner),
            Call::Effect(Effect::Taken),
            Call::CompositeEntry(Composite::Inner),
            Call::StateEntry(State::Beside),
        ]
    );
    assert_eq!(local_machine.state(), Some(&State::Beside));
    assert_eq!(external_machine.state(), Some(&State::Beside));
}

// uml[verify sm.meta.local-kind-literal]
#[test]
fn local_transition_exits_the_composites_below_the_answering_composite() {
    let (mut machine, mut trace) = started::<ToDeep>();

    let response = machine.handle([(OUTER, local_to(State::Shallow))], &mut trace);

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
            Call::Effect(Effect::Taken),
            Call::StateEntry(State::Shallow),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Shallow));
}

// sotu[verify am.entry-behavior]
// uml[verify sm.trans.local-group-transition]
#[test]
fn local_transition_to_a_nested_leaf_enters_the_composite_between() {
    let (mut machine, mut trace) = started::<ToShallow>();

    let response = machine.handle([(OUTER, local_to(State::Deep))], &mut trace);

    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Shallow),
            Call::CompositeEvent(Composite::Outer),
            Call::StateExit(State::Shallow),
            Call::Effect(Effect::Taken),
            Call::CompositeEntry(Composite::Inner),
            Call::StateEntry(State::Deep),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Deep));
}

// sotu[verify am.entry-behavior]
#[test]
fn local_transition_to_a_nested_composite_enters_it_by_default() {
    let (mut machine, mut trace) = started::<ToShallow>();

    let response = machine.handle(
        [(
            OUTER,
            Answer::LocalTransition(
                Destination::Composite(Composite::Inner),
                Some(Effect::Taken),
            ),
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
            Call::StateEvent(State::Shallow),
            Call::CompositeEvent(Composite::Outer),
            Call::StateExit(State::Shallow),
            Call::Effect(Effect::Taken),
            Call::CompositeEntry(Composite::Inner),
            Call::Effect(Effect::InnerInitial),
            Call::StateEntry(State::Deep),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Deep));
}

#[test]
fn local_transition_without_an_effect_calls_no_effect_function() {
    let (mut machine, mut trace) = started::<ToDeep>();

    let response = machine.handle(
        [(
            INNER,
            Answer::LocalTransition(Destination::State(State::Beside), None),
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
            Call::CompositeEvent(Composite::Inner),
            Call::StateExit(State::Deep),
            Call::StateEntry(State::Beside),
        ]
    );
}

// uml[verify sm.meta.local-kind-literal]
#[test]
fn local_transition_to_the_active_leaf_exits_and_enters_it_again() {
    let (mut machine, mut trace) = started::<ToBeside>();

    let response = machine.handle([(INNER, local_to(State::Beside))], &mut trace);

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
            Call::Effect(Effect::Taken),
            Call::StateEntry(State::Beside),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Beside));
}
