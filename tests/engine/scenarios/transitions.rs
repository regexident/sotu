//! Tests of the exits, the effect and the entries of an external transition.
//!
//! Each test names the source state, the target and the active leaf of a row
//! of the boundary table, and asserts the complete trace of calls.

use std::mem;
use std::vec;

use super::started;
use crate::machine::{
    Answer, Call, Composite, Destination, Effect, Node, State, ToBeside, ToDeep, ToFinished, ToIdle,
};
use sotu::Response;

const IDLE: Node = Node::State(State::Idle);
const DEEP: Node = Node::State(State::Deep);
const BESIDE: Node = Node::State(State::Beside);
const FINISHED: Node = Node::State(State::Finished);
const INNER: Node = Node::Composite(Composite::Inner);
const OUTER: Node = Node::Composite(Composite::Outer);
const SIDE: Node = Node::Composite(Composite::Side);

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

// MARK: Composite source

#[test]
fn composite_source_exits_its_active_leaf_and_itself_but_not_its_parent() {
    let (mut machine, mut trace) = started::<ToDeep>();

    let response = machine.handle([(INNER, to(State::Shallow))], &mut trace);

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
            Call::CompositeExit(Composite::Inner),
            Call::Effect(Effect::Taken),
            Call::StateEntry(State::Shallow),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Shallow));
}

// MARK: Different parents

#[test]
fn composite_target_in_another_composite_state_is_entered_by_default() {
    let (mut machine, mut trace) = started::<ToDeep>();

    let response = machine.handle([(OUTER, to_composite(Composite::Side))], &mut trace);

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
            Call::Effect(Effect::Taken),
            Call::CompositeEntry(Composite::Side),
            Call::StateEntry(State::Aux),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Aux));
}

// MARK: Final state

// uml[verify sm.meta.final-state-no-outgoing]
#[test]
fn a_final_state_does_not_answer_an_event_that_its_composite_state_answers() {
    let (mut machine, mut trace) = started::<ToFinished>();

    let response = machine.handle(
        [(FINISHED, to(State::Beside)), (SIDE, to(State::Idle))],
        &mut trace,
    );

    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    assert_eq!(
        trace,
        vec![
            Call::CompositeEvent(Composite::Side),
            Call::CompositeExit(Composite::Side),
            Call::Effect(Effect::Taken),
            Call::StateEntry(State::Idle),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Idle));
}

// MARK: Sequence of events

// sotu[verify vp.dispatch-order]
// sotu[verify vp.run-to-completion]
// uml[verify sm.evt.wait-point-persists]
// uml[verify sm.evt.one-occurrence-at-a-time]
// uml[verify sm.hier.active-configuration]
// uml[verify sm.hier.active-state]
// uml[verify sm.hier.always-in-configuration]
#[test]
fn each_call_handles_one_event_and_leaves_the_machine_in_one_stable_configuration() {
    let (mut machine, mut trace) = started::<ToIdle>();

    let response = machine.handle([(IDLE, to(State::Deep))], &mut trace);

    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    assert_eq!(machine.state(), Some(&State::Deep));
    assert!(!machine.is_poisoned());
    assert_eq!(
        mem::take(&mut trace),
        vec![
            Call::StateEvent(State::Idle),
            Call::StateExit(State::Idle),
            Call::Effect(Effect::Taken),
            Call::CompositeEntry(Composite::Outer),
            Call::CompositeEntry(Composite::Inner),
            Call::StateEntry(State::Deep),
        ]
    );

    let response = machine.handle([(DEEP, to(State::Beside))], &mut trace);

    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    assert_eq!(machine.state(), Some(&State::Beside));
    assert!(!machine.is_poisoned());
    assert_eq!(
        mem::take(&mut trace),
        vec![
            Call::StateEvent(State::Deep),
            Call::StateExit(State::Deep),
            Call::Effect(Effect::Taken),
            Call::StateEntry(State::Beside),
        ]
    );

    let response = machine.handle([(BESIDE, to(State::Aux))], &mut trace);

    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    assert_eq!(machine.state(), Some(&State::Aux));
    assert!(!machine.is_poisoned());
    assert_eq!(
        mem::take(&mut trace),
        vec![
            Call::StateEvent(State::Beside),
            Call::StateExit(State::Beside),
            Call::CompositeExit(Composite::Inner),
            Call::CompositeExit(Composite::Outer),
            Call::Effect(Effect::Taken),
            Call::CompositeEntry(Composite::Side),
            Call::StateEntry(State::Aux),
        ]
    );

    let response = machine.handle([(Node::State(State::Aux), to(State::Idle))], &mut trace);

    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    assert_eq!(machine.state(), Some(&State::Idle));
    assert!(!machine.is_poisoned());
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Aux),
            Call::StateExit(State::Aux),
            Call::CompositeExit(Composite::Side),
            Call::Effect(Effect::Taken),
            Call::StateEntry(State::Idle),
        ]
    );
}
