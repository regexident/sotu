//! Tests of history in nested composite states and of the end of the life of a
//! record.
//!
//! All tests use deep history.

use std::vec;
use std::vec::Vec;

use super::history::{DeepHistory, IDLE, go, history_of, leave, moved, started_at};
use super::{StateMachine, Uninitialized};
use crate::machine::{
    Answer, Call, Choice, Composite, Destination, Effect, Fault, Node, Rig, RigError, Scenario,
    State, take_records,
};
use sotu::{Failure, HistoryKind, Never, Response, Target};

const BESIDE: Node = Node::State(State::Beside);
const SHALLOW: Node = Node::State(State::Shallow);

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

/// A scenario with deep history for every composite state and a recovery
/// function that goes to `Idle`. A failing effect then leaves the active
/// composite states without an exit.
struct Recovering;

impl Scenario for Recovering {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::state(State::Idle)
    }

    fn recovery<E: RigError>() -> Option<Target<Rig<Self, E>>> {
        Some(Target::state(State::Idle))
    }

    fn history(_composite: Composite) -> Option<HistoryKind> {
        Some(HistoryKind::Deep)
    }
}

// sotu[verify history.after-failure]
// sotu[verify history.record+4]
#[test]
fn a_restore_keeps_the_record_for_the_next_history_after_a_failure_abandons_the_composite_state() {
    // Each case fails after `Beside` exited, and the transition does not exit
    // `Outer`. The recovery function drops `Outer` without an exit, so nothing
    // records it. Its slot still holds the record that the restore read.
    for (call, destination, effect, records) in [
        (
            Call::Effect(Effect::Chosen),
            State::Deep,
            Some(Effect::Chosen),
            vec![],
        ),
        // `Shallow` is active in `Outer` during its entry, but it is not the
        // leaf of an exit of `Outer`. Only `Inner` exits and records.
        (
            Call::StateEntry(State::Shallow),
            State::Shallow,
            None,
            vec![(Composite::Inner, State::Beside)],
        ),
    ] {
        let mut trace = Vec::new();
        let Ok(mut machine) =
            Uninitialized::new(Rig::<Recovering, Fault>::failing_on(call)).try_init(&mut trace)
        else {
            panic!("the initial transition does not call {call:?}");
        };
        let mut step = |machine: &mut StateMachine<Rig<Recovering, Fault>>, script| {
            trace.clear();

            machine.handle(script, &mut trace)
        };

        for script in [
            go(IDLE, Destination::State(State::Beside)),
            leave(BESIDE),
            history_of(Composite::Outer),
        ] {
            let response = step(&mut machine, script);

            assert!(
                matches!(response, Ok(Response::Transitioned)),
                "{call:?}: {response:?}"
            );
        }

        assert_eq!(machine.state(), Some(&State::Beside), "{call:?}");
        drop(take_records());

        let result = step(
            &mut machine,
            [(
                BESIDE,
                Answer::Transition(Destination::State(destination), effect),
            )],
        );

        let Err(Failure::Execution(failed)) = result else {
            panic!("{call:?}: expected an execution failure, got {result:?}");
        };
        assert_eq!(failed.error, Fault(call));
        assert!(failed.recovered, "{call:?}");
        assert_eq!(machine.state(), Some(&State::Idle), "{call:?}");
        assert_eq!(take_records(), records, "{call:?}");

        let response = step(&mut machine, history_of(Composite::Outer));

        assert!(
            matches!(response, Ok(Response::Transitioned)),
            "{call:?}: {response:?}"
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
            ],
            "{call:?}"
        );
        assert_eq!(machine.state(), Some(&State::Beside), "{call:?}");
    }
}

// sotu[verify history.record+4]
#[test]
fn a_step_that_fails_before_its_choice_keeps_the_record_above_the_boundary() {
    let call = Call::Effect(Effect::Chosen);
    let mut trace = Vec::new();
    let Ok(mut machine) =
        Uninitialized::new(Rig::<Recovering, Fault>::failing_on(call)).try_init(&mut trace)
    else {
        panic!("the initial transition does not call {call:?}");
    };
    let response = machine.handle(go(IDLE, Destination::State(State::Beside)), &mut trace);

    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    drop(take_records());
    trace.clear();

    // The choice lies in `Inner`, so the failing effect runs while `Inner` and
    // `Outer` are still active and after `Beside` exited.
    let result = machine.handle(
        [(
            BESIDE,
            Answer::Transition(Destination::Choice(Choice::InInner), Some(Effect::Chosen)),
        )],
        &mut trace,
    );

    let Err(Failure::Execution(failed)) = result else {
        panic!("expected an execution failure, got {result:?}");
    };
    assert!(failed.recovered);
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Beside),
            Call::StateExit(State::Beside),
            call,
            Call::Recovery,
            Call::StateEntry(State::Idle),
        ]
    );
    assert_eq!(
        take_records(),
        vec![
            (Composite::Inner, State::Beside),
            (Composite::Outer, State::Beside),
        ]
    );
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
            Call::StateEntry(State::Beside),
        ]
    );
}

// sotu[verify history.record+4]
// sotu[verify lifecycle.reset+1]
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

// sotu[verify history.record+4]
#[test]
fn a_machine_that_resumes_at_a_state_has_empty_history() {
    let mut machine = Uninitialized::new(Rig::<DeepHistory, Never>::new()).resume(State::Idle);
    let mut trace = Vec::new();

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
