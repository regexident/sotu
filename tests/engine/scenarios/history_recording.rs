//! Tests of what an exit records in the history of the composite states.
//!
//! The store of the machine appends each record to a log. The tests read the
//! log with `take_records`, so they show which composite states record which
//! leaf, and in which order.

use std::vec;
use std::vec::Vec;

use super::Uninitialized;
use super::history::{ShallowHistory, go, leave, moved, started_at};
use crate::machine::{
    Call, Composite, Destination, ExitPoint, Fault, Node, Rig, RigError, Scenario, State, ToBeside,
    take_records,
};
use sotu::{Failure, Response, Target, Termination};

const BESIDE: Node = Node::State(State::Beside);
const SHALLOW: Node = Node::State(State::Shallow);
const OUTER: Node = Node::Composite(Composite::Outer);

// uml[verify sm.pseudo.history-purpose]
// sotu[verify history.record+2]
#[test]
fn leaving_the_outer_composite_state_records_the_leaf_in_each_exited_slot() {
    let (mut machine, mut trace) = started_at::<ShallowHistory>(State::Beside);

    let response = machine.handle(leave(BESIDE), &mut trace);

    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Beside),
            Call::StateExit(State::Beside),
            Call::CompositeExit(Composite::Inner),
            Call::CompositeExit(Composite::Outer),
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
}

// sotu[verify history.record+2]
#[test]
fn a_composite_state_that_answers_records_the_leaf_that_was_active_before_the_step() {
    let (mut machine, mut trace) = started_at::<ShallowHistory>(State::Beside);

    let response = machine.handle(leave(OUTER), &mut trace);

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
}

// sotu[verify history.record+2]
#[test]
fn a_transition_records_only_in_the_composite_states_that_it_exits() {
    let (mut machine, mut trace) = started_at::<ShallowHistory>(State::Beside);

    moved(
        &mut machine,
        go(BESIDE, Destination::State(State::Shallow)),
        &mut trace,
    );

    // `Outer` stays active, so it records nothing.
    assert_eq!(take_records(), vec![(Composite::Inner, State::Beside)]);

    moved(&mut machine, leave(SHALLOW), &mut trace);

    assert_eq!(take_records(), vec![(Composite::Outer, State::Shallow)]);
}

/// A scenario with the initial leaf `Idle` and shallow history. The initial
/// transition of `Inner` goes to the exit point.
struct InnerInitialExits;

impl Scenario for InnerInitialExits {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::state(State::Idle)
    }

    fn composite_initial<E: RigError>(composite: Composite) -> Option<Target<Rig<Self, E>>> {
        match composite {
            Composite::Inner => Some(Target::exit(ExitPoint::Leave)),
            _ => None,
        }
    }
}

// sotu[verify history.record+2]
#[test]
fn an_exit_point_that_an_initial_transition_reaches_records_the_leaf_in_a_composite_state_that_it_exits()
 {
    let (mut machine, mut trace) = started_at::<InnerInitialExits>(State::Shallow);
    drop(take_records());

    let response = machine.handle(
        go(SHALLOW, Destination::Composite(Composite::Inner)),
        &mut trace,
    );

    assert!(matches!(response, Ok(Response::Terminated)), "{response:?}");
    // `Outer` is above the boundary of the transition. Only the exit point
    // exits it, when the leaf is gone.
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Shallow),
            Call::StateExit(State::Shallow),
            Call::CompositeEntry(Composite::Inner),
            Call::CompositeExit(Composite::Inner),
            Call::CompositeExit(Composite::Outer),
        ]
    );
    assert_eq!(take_records(), vec![(Composite::Outer, State::Shallow)]);
}

// sotu[verify history.record+2]
#[test]
fn a_transition_to_terminate_exits_no_state_and_records_nothing() {
    let (mut machine, mut trace) = started_at::<ShallowHistory>(State::Beside);

    let response = machine.handle(go(BESIDE, Destination::Terminate), &mut trace);

    assert!(matches!(response, Ok(Response::Terminated)), "{response:?}");
    assert_eq!(trace, vec![Call::StateEvent(State::Beside)]);
    assert!(matches!(
        machine.termination(),
        Some(Termination::Terminated)
    ));
    assert_eq!(take_records(), vec![]);
}

// sotu[verify history.record+2]
#[test]
fn a_transition_to_a_final_state_of_the_top_region_records_only_its_own_exits() {
    let (mut machine, mut trace) = started_at::<ShallowHistory>(State::Beside);

    let response = machine.handle(go(BESIDE, Destination::State(State::Done)), &mut trace);

    assert!(matches!(response, Ok(Response::Terminated)), "{response:?}");
    assert!(matches!(
        machine.termination(),
        Some(Termination::Completed)
    ));
    // The exits of `Inner` and `Outer` recorded the leaf. The final state of
    // the top region has no composite state to record for.
    assert_eq!(
        take_records(),
        vec![
            (Composite::Inner, State::Beside),
            (Composite::Outer, State::Beside),
        ]
    );
}

// sotu[verify history.record+2]
#[test]
fn a_failing_exit_behavior_of_the_leaf_keeps_the_records_that_the_step_made_before_it() {
    let call = Call::StateExit(State::Beside);
    let mut trace = Vec::new();
    let Ok(mut machine) =
        Uninitialized::new(Rig::<ToBeside, Fault>::failing_on(call)).try_init(&mut trace)
    else {
        panic!("the initial transition does not call {call:?}");
    };
    drop(take_records());
    trace.clear();

    let result = machine.handle(leave(BESIDE), &mut trace);

    let Err(Failure::Execution(failed)) = result else {
        panic!("expected an execution failure, got {result:?}");
    };
    assert_eq!(failed.error, Fault(call));
    assert_eq!(trace, vec![Call::StateEvent(State::Beside), call]);
    // The records exist before the exit behavior of the leaf runs, and the
    // failure does not undo them.
    assert_eq!(
        take_records(),
        vec![
            (Composite::Inner, State::Beside),
            (Composite::Outer, State::Beside),
        ]
    );
}
