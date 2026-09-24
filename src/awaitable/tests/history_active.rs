//! Tests of a transition to the history of a composite state that is active.
//!
//! The target of the transition lies in the composite state. If the source
//! lies inside the composite state too, the composite state neither exits nor
//! enters. All tests use deep history.

use std::vec;

use super::history::{DeepHistory, IDLE, go, leave, moved, started_at};
use super::rig::{Answer, Call, Composite, Destination, Effect, Node, State, take_records};

const BESIDE: Node = Node::State(State::Beside);
const SHALLOW: Node = Node::State(State::Shallow);
const OUTER: Node = Node::Composite(Composite::Outer);

// uml[verify sm.pseudo.history-applies-to-region]
// uml[verify sm.pseudo.history-purpose]
#[test]
fn local_transition_of_a_composite_state_to_its_own_history_restores_without_its_exit_or_entry() {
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

    // The exit of `Shallow` does not replace the record of `Outer`, because
    // `Outer` does not exit.
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Shallow),
            Call::CompositeEvent(Composite::Outer),
            Call::StateExit(State::Shallow),
            Call::Effect(Effect::Taken),
            Call::CompositeEntry(Composite::Inner),
            Call::StateEntry(State::Beside),
        ]
    );
    assert_eq!(take_records(), vec![]);
    assert_eq!(machine.state(), Some(&State::Beside));
}

// uml[verify sm.pseudo.history-applies-to-region]
#[test]
fn transition_of_a_descendant_to_the_history_of_an_active_composite_state_keeps_it_active() {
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

    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Beside),
            Call::StateExit(State::Beside),
            Call::CompositeExit(Composite::Inner),
            Call::Effect(Effect::Taken),
            Call::StateEntry(State::Shallow),
        ]
    );
    assert_eq!(take_records(), vec![(Composite::Inner, State::Beside)]);
    assert_eq!(machine.state(), Some(&State::Shallow));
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
