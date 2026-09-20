//! Tests of history in nested composite states and of the end of the life of a
//! record.
//!
//! All tests use deep history.

use std::vec;

use super::history::{DeepHistory, go, history_of, leave, moved, started_at};
use super::rig::{Answer, Call, Composite, Destination, Effect, Node, State, take_records};

const BESIDE: Node = Node::State(State::Beside);
const SHALLOW: Node = Node::State(State::Shallow);
const OUTER: Node = Node::Composite(Composite::Outer);

// uml[verify sm.pseudo.history-applies-to-region]
// uml[verify sm.pseudo.history-purpose]
// uml[verify sm.pseudo.deep-history-restores]
#[test]
fn the_history_of_each_nested_composite_state_restores_its_own_record() {
    let (mut machine, mut trace) = started_at::<DeepHistory>(State::Beside);

    // `Inner` exits and records `Beside`. `Outer` stays active.
    moved(
        &mut machine,
        go(BESIDE, Destination::State(State::Shallow)),
        &mut trace,
    );
    assert_eq!(take_records(), vec![(Composite::Inner, State::Beside)]);

    // `Outer` exits and records `Shallow`.
    moved(&mut machine, leave(SHALLOW), &mut trace);
    assert_eq!(take_records(), vec![(Composite::Outer, State::Shallow)]);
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

    // The restoration of `Outer` leaves the record of `Inner` as it is.
    moved(&mut machine, leave(SHALLOW), &mut trace);
    assert_eq!(take_records(), vec![(Composite::Outer, State::Shallow)]);
    trace.clear();

    moved(&mut machine, history_of(Composite::Inner), &mut trace);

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

#[test]
fn a_restoration_consumes_the_record_so_that_the_next_history_target_enters_by_default() {
    let (mut machine, mut trace) = started_at::<DeepHistory>(State::Beside);
    moved(&mut machine, leave(BESIDE), &mut trace);
    moved(&mut machine, history_of(Composite::Outer), &mut trace);
    assert_eq!(machine.state(), Some(&State::Beside));
    trace.clear();

    moved(
        &mut machine,
        [(
            OUTER,
            Answer::LocalTransition(Destination::History(Composite::Outer), Some(Effect::Taken)),
        )],
        &mut trace,
    );

    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Beside),
            Call::CompositeEvent(Composite::Inner),
            Call::CompositeEvent(Composite::Outer),
            Call::StateExit(State::Beside),
            Call::CompositeExit(Composite::Inner),
            Call::Effect(Effect::Taken),
            Call::Effect(Effect::OuterInitial),
            Call::CompositeEntry(Composite::Inner),
            Call::Effect(Effect::InnerInitial),
            Call::StateEntry(State::Deep),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Deep));
}

// sotu[verify lifecycle.reset]
#[test]
fn reset_empties_the_records_of_every_composite_state() {
    let (mut machine, mut trace) = started_at::<DeepHistory>(State::Beside);
    moved(&mut machine, leave(BESIDE), &mut trace);
    machine.reset(&mut trace);
    trace.clear();

    moved(&mut machine, history_of(Composite::Outer), &mut trace);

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
