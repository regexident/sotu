//! Tests of deep history.
//!
//! A deep history target restores the leaf that was active, and enters every
//! composite state on the way to it without its initial transition.

use std::vec;

use super::history::{DeepHistory, history_of, leave, moved, started_at};
use crate::machine::{Call, Composite, Effect, Node, State};

const BESIDE: Node = Node::State(State::Beside);
const SHALLOW: Node = Node::State(State::Shallow);

// uml[verify sm.pseudo.history-kinds]
// uml[verify sm.pseudo.deep-history-restores]
// uml[verify sm.pseudo.deep-history-variable]
// uml[verify sm.entry.deep-history-entry]
#[test]
fn deep_history_restores_a_leaf_two_levels_below_without_any_initial_transition() {
    let (mut machine, mut trace) = started_at::<DeepHistory>(State::Beside);
    moved(&mut machine, leave(BESIDE), &mut trace);
    trace.clear();

    moved(&mut machine, history_of(Composite::Outer), &mut trace);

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

// uml[verify sm.pseudo.deep-history-restores]
// uml[verify sm.entry.deep-history-entry]
#[test]
fn deep_history_restores_a_leaf_directly_in_the_composite_state() {
    let (mut machine, mut trace) = started_at::<DeepHistory>(State::Shallow);
    moved(&mut machine, leave(SHALLOW), &mut trace);
    trace.clear();

    moved(&mut machine, history_of(Composite::Outer), &mut trace);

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
