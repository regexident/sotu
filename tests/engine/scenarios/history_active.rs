//! Tests of a transition to the history of a composite state that is active.
//!
//! The target of the transition lies in the composite state. If the source
//! lies inside the composite state too, the composite state neither exits nor
//! enters. The transition records the composite state first, so the
//! restoration enters the leaf that was active when the transition began. All
//! tests use deep history.

use std::vec;

use super::history::{DeepHistory, IDLE, go, leave, moved, started_at};
use crate::machine::{Answer, Call, Composite, Destination, Effect, Node, State, take_records};

const BESIDE: Node = Node::State(State::Beside);
const SHALLOW: Node = Node::State(State::Shallow);
const OUTER: Node = Node::Composite(Composite::Outer);

// uml[verify sm.pseudo.history-applies-to-region]
// uml[verify sm.pseudo.history-purpose]
// sotu[verify history.record]
#[test]
fn local_transition_of_a_composite_state_to_its_own_history_restores_the_active_leaf() {
    let (mut machine, mut trace) = started_at::<DeepHistory>(State::Beside);
    moved(&mut machine, leave(BESIDE), &mut trace);
    moved(
        &mut machine,
        go(IDLE, Destination::State(State::Shallow)),
        &mut trace,
    );
    assert_eq!(
        take_records(),
        vec![
            (Composite::Inner, State::Beside),
            (Composite::Outer, State::Beside),
        ]
    );
    trace.clear();

    moved(
        &mut machine,
        [(
            OUTER,
            Answer::LocalTransition(Destination::History(Composite::Outer), Some(Effect::Taken)),
        )],
        &mut trace,
    );

    // `Outer` does not exit, but the history target records it with the leaf
    // `Shallow` that was active when the transition began. The restoration
    // enters this leaf and not the record `Beside` of the last exit.
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Shallow),
            Call::CompositeEvent(Composite::Outer),
            Call::StateExit(State::Shallow),
            Call::Effect(Effect::Taken),
            Call::StateEntry(State::Shallow),
        ]
    );
    assert_eq!(take_records(), vec![(Composite::Outer, State::Shallow)]);
    assert_eq!(machine.state(), Some(&State::Shallow));
}

// uml[verify sm.pseudo.history-applies-to-region]
// sotu[verify history.record]
#[test]
fn transition_of_a_descendant_to_the_history_of_an_active_composite_state_restores_its_leaf() {
    let (mut machine, mut trace) = started_at::<DeepHistory>(State::Shallow);
    moved(&mut machine, leave(SHALLOW), &mut trace);
    moved(
        &mut machine,
        go(IDLE, Destination::State(State::Beside)),
        &mut trace,
    );
    assert_eq!(take_records(), vec![(Composite::Outer, State::Shallow)]);
    trace.clear();

    moved(
        &mut machine,
        [(
            BESIDE,
            Answer::Transition(Destination::History(Composite::Outer), Some(Effect::Taken)),
        )],
        &mut trace,
    );

    // `Inner` exits and records the leaf `Beside`. `Outer` stays active, and
    // the history target records it with the same leaf. The restoration enters
    // `Beside` again, and not the record `Shallow` of the last exit of `Outer`.
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Beside),
            Call::StateExit(State::Beside),
            Call::CompositeExit(Composite::Inner),
            Call::Effect(Effect::Taken),
            Call::CompositeEntry(Composite::Inner),
            Call::StateEntry(State::Beside),
        ]
    );
    assert_eq!(
        take_records(),
        vec![
            (Composite::Inner, State::Beside),
            (Composite::Outer, State::Beside),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Beside));
}

#[test]
fn external_transition_of_a_composite_state_to_its_own_history_restores_the_leaf_of_that_exit() {
    let (mut machine, mut trace) = started_at::<DeepHistory>(State::Shallow);
    moved(&mut machine, leave(SHALLOW), &mut trace);
    moved(
        &mut machine,
        go(IDLE, Destination::State(State::Beside)),
        &mut trace,
    );
    assert_eq!(take_records(), vec![(Composite::Outer, State::Shallow)]);
    trace.clear();

    moved(
        &mut machine,
        [(
            OUTER,
            Answer::Transition(Destination::History(Composite::Outer), Some(Effect::Taken)),
        )],
        &mut trace,
    );

    // `Outer` exits and enters again. Its exit replaces the old record
    // `Shallow` with `Beside`, and the restoration reads that record.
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
            Call::StateEntry(State::Beside),
        ]
    );
    assert_eq!(
        take_records(),
        vec![
            (Composite::Inner, State::Beside),
            (Composite::Outer, State::Beside),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Beside));
}
