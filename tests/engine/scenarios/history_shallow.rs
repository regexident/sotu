//! Tests of shallow history.
//!
//! A shallow history target restores the direct substate that was active. A
//! composite state below it is entered by default, so its initial effect runs.

use std::vec;

use super::history::{ShallowHistory, ShallowWithDefault, history_of, leave, moved, started_at};
use super::started;
use crate::machine::{Call, Composite, Effect, Node, Rig, RigError, Scenario, State, take_records};
use sotu::{HistoryKind, Response, Target};

const BESIDE: Node = Node::State(State::Beside);
const SHALLOW: Node = Node::State(State::Shallow);

// uml[verify sm.pseudo.history-kinds]
// uml[verify sm.pseudo.shallow-history-restores]
// uml[verify sm.pseudo.shallow-history-variable]
// uml[verify sm.entry.shallow-history-entry]
#[test]
fn shallow_history_enters_the_composite_state_above_a_deeper_leaf_by_default() {
    let (mut machine, mut trace) = started_at::<ShallowHistory>(State::Beside);
    moved(&mut machine, leave(BESIDE), &mut trace);
    trace.clear();

    let response = machine.handle(history_of(Composite::Outer), &mut trace);

    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    // `Inner` is entered by default. Its initial transition runs and makes
    // `Deep` the leaf, not the recorded `Beside`. The initial transition of
    // `Outer` does not run.
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Idle),
            Call::StateExit(State::Idle),
            Call::Effect(Effect::Taken),
            Call::CompositeEntry(Composite::Outer),
            Call::CompositeEntry(Composite::Inner),
            Call::Effect(Effect::InnerInitial),
            Call::StateEntry(State::Deep),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Deep));
}

// uml[verify sm.pseudo.shallow-history-restores]
// uml[verify sm.pseudo.shallow-history-variable]
// uml[verify sm.entry.shallow-history-entry]
#[test]
fn shallow_history_restores_a_leaf_directly_in_the_composite_state() {
    let (mut machine, mut trace) = started_at::<ShallowHistory>(State::Shallow);
    moved(&mut machine, leave(SHALLOW), &mut trace);
    assert_eq!(take_records(), vec![(Composite::Outer, State::Shallow)]);
    trace.clear();

    let response = machine.handle(history_of(Composite::Outer), &mut trace);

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
            Call::StateEntry(State::Shallow),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Shallow));
}

// uml[verify sm.pseudo.shallow-history-restores]
// uml[verify sm.entry.shallow-history-entry]
#[test]
fn shallow_history_of_an_inner_composite_state_enters_the_outer_one_without_its_initial_transition()
{
    let (mut machine, mut trace) = started_at::<ShallowHistory>(State::Beside);
    moved(&mut machine, leave(BESIDE), &mut trace);
    trace.clear();

    let response = machine.handle(history_of(Composite::Inner), &mut trace);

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
            Call::StateEntry(State::Beside),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Beside));
}

// sotu[verify am.default-history]
#[test]
fn the_default_history_target_is_not_used_after_a_composite_state_exited() {
    let (mut machine, mut trace) = started_at::<ShallowWithDefault>(State::Beside);
    moved(&mut machine, leave(BESIDE), &mut trace);
    trace.clear();

    let response = machine.handle(history_of(Composite::Outer), &mut trace);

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
            Call::Effect(Effect::InnerInitial),
            Call::StateEntry(State::Deep),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Deep));
}

// MARK: History that the composite state does not have

/// A scenario in which no composite state has history.
struct WithoutHistory;

impl Scenario for WithoutHistory {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::state(State::Idle)
    }

    fn history(_composite: Composite) -> Option<HistoryKind> {
        None
    }
}

#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "needs a composite state that has history")]
fn history_target_of_a_composite_state_without_history_asserts_in_a_debug_build() {
    let (mut machine, mut trace) = started::<WithoutHistory>();

    let _ = machine.handle(history_of(Composite::Outer), &mut trace);
}

// uml[verify sm.pseudo.default-entry-fallback]
#[cfg(not(debug_assertions))]
#[test]
fn history_target_of_a_composite_state_without_history_enters_it_by_default_in_a_release_build() {
    let (mut machine, mut trace) = started::<WithoutHistory>();

    let response = machine.handle(history_of(Composite::Outer), &mut trace);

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
