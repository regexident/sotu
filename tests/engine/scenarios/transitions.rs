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
fn siblings_below_different_parents_use_the_top_region_as_boundary() {
    let (mut machine, mut trace) = started::<ToDeep>();

    let response = machine.handle([(DEEP, to(State::Aux))], &mut trace);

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
            Call::CompositeExit(Composite::Outer),
            Call::Effect(Effect::Taken),
            Call::CompositeEntry(Composite::Side),
            Call::StateEntry(State::Aux),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Aux));
}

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

#[test]
fn transition_from_the_top_region_into_a_nested_leaf_enters_each_composite_state() {
    let (mut machine, mut trace) = started::<ToIdle>();

    let response = machine.handle([(IDLE, to(State::Deep))], &mut trace);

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
            Call::CompositeEntry(Composite::Inner),
            Call::StateEntry(State::Deep),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Deep));
}

#[test]
fn transition_from_the_top_region_to_a_composite_state_runs_its_initial_transitions() {
    let (mut machine, mut trace) = started::<ToIdle>();

    let response = machine.handle([(IDLE, to_composite(Composite::Outer))], &mut trace);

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

// MARK: Final state

#[test]
fn leaving_a_final_state_runs_no_exit_behavior_for_it() {
    let (mut machine, mut trace) = started::<ToFinished>();

    let response = machine.handle([(SIDE, to(State::Idle))], &mut trace);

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

#[test]
fn a_final_state_leaves_an_event_that_no_state_answers_discarded() {
    let (mut machine, mut trace) = started::<ToFinished>();

    let response = machine.handle([(FINISHED, to(State::Beside))], &mut trace);

    assert!(matches!(response, Ok(Response::Discarded)), "{response:?}");
    assert_eq!(trace, vec![Call::CompositeEvent(Composite::Side)]);
    assert_eq!(machine.state(), Some(&State::Finished));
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
