//! Tests of a history target whose composite state last exited from a final
//! state that it contains directly.
//!
//! A final state is never restored. The history target enters the default
//! history target of the composite state if it has one, and the composite state
//! by default otherwise. The two history kinds behave in the same way.

use std::vec;
use std::vec::Vec;

use super::history::{
    DeepHistory, DeepWithDefault, ShallowHistory, ShallowWithDefault, history_of, leave, moved,
    started_at,
};
use crate::machine::{Call, Composite, Effect, Node, Scenario, State, take_records};

const SIDE: Node = Node::Composite(Composite::Side);

/// Exits `Side` from its final state `Finished`, restores it with a history
/// target, and returns the trace of the restoration.
fn restore_after_exit_from_a_final_state<S: Scenario>() -> Vec<Call> {
    let (mut machine, mut trace) = started_at::<S>(State::Finished);
    moved(&mut machine, leave(SIDE), &mut trace);
    assert_eq!(take_records(), vec![(Composite::Side, State::Finished)]);
    trace.clear();

    moved(&mut machine, history_of(Composite::Side), &mut trace);

    trace
}

/// The trace of the restoration when the machine enters `Side` by default.
fn entry_by_default() -> Vec<Call> {
    vec![
        Call::StateEvent(State::Idle),
        Call::StateExit(State::Idle),
        Call::Effect(Effect::Taken),
        Call::CompositeEntry(Composite::Side),
        Call::StateEntry(State::Aux),
    ]
}

/// The trace of the restoration when the machine enters the default history
/// target of `Side`.
fn entry_by_default_history_target() -> Vec<Call> {
    vec![
        Call::StateEvent(State::Idle),
        Call::StateExit(State::Idle),
        Call::Effect(Effect::Taken),
        Call::CompositeEntry(Composite::Side),
        Call::Effect(Effect::Chosen),
        Call::StateEntry(State::Aux),
    ]
}

// uml[verify sm.pseudo.default-entry-fallback]
// uml[verify sm.pseudo.shallow-history-restores]
#[test]
fn shallow_history_after_exit_from_a_final_state_enters_the_composite_state_by_default() {
    assert_eq!(
        restore_after_exit_from_a_final_state::<ShallowHistory>(),
        entry_by_default()
    );
}

// uml[verify sm.pseudo.default-entry-fallback]
// uml[verify sm.pseudo.deep-history-restores]
#[test]
fn deep_history_after_exit_from_a_final_state_enters_the_composite_state_by_default() {
    assert_eq!(
        restore_after_exit_from_a_final_state::<DeepHistory>(),
        entry_by_default()
    );
}

// uml[verify sm.pseudo.default-history-transition]
// sotu[verify am.default-history]
#[test]
fn shallow_history_after_exit_from_a_final_state_enters_the_default_history_target() {
    assert_eq!(
        restore_after_exit_from_a_final_state::<ShallowWithDefault>(),
        entry_by_default_history_target()
    );
}

// uml[verify sm.pseudo.default-history-transition]
// sotu[verify am.default-history]
#[test]
fn deep_history_after_exit_from_a_final_state_enters_the_default_history_target() {
    assert_eq!(
        restore_after_exit_from_a_final_state::<DeepWithDefault>(),
        entry_by_default_history_target()
    );
}
