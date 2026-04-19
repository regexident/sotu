//! Tests of the recovery function of a machine: the failure of a behavior
//! during a transition, and the transition from the top region to the recovery
//! target.
//!
//! The machine starts in `Shallow` and has a recovery function that names
//! `Beside` with the effect `Start`. The transition `SHALLOW_TO_AUX` exits two
//! states, runs one effect and enters two states. None of the calls of the
//! recovery target occurs in this transition, so a call that fails in one of
//! them never fails again in the recovery target.

use std::vec;
use std::vec::Vec;

use super::rig::{
    Answer, Call, Composite, Destination, Effect, Event, Fault, Node, Rig, RigError, Scenario,
    State,
};
use crate::blocking::{StateMachine, Uninitialized};
use crate::{Failed, Failure, Response, Target};

const SHALLOW: Node = Node::State(State::Shallow);
const BESIDE: Node = Node::State(State::Beside);

/// The initial leaf is `Shallow`. The recovery function names `Beside`.
struct Recovering;

impl Scenario for Recovering {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::state(State::Shallow)
    }

    fn recovery<E: RigError>() -> Option<Target<Rig<Self, E>>> {
        Some(Target::state(State::Beside).with(Effect::Start))
    }
}

const SHALLOW_TO_AUX: [(Node, Answer); 1] = [(
    SHALLOW,
    Answer::Transition(Destination::State(State::Aux), Some(Effect::Taken)),
)];

/// The calls of the transition into the recovery target.
fn beside_entry_trace() -> Vec<Call> {
    vec![
        Call::Recovery,
        Call::Effect(Effect::Start),
        Call::CompositeEntry(Composite::Outer),
        Call::CompositeEntry(Composite::Inner),
        Call::StateEntry(State::Beside),
    ]
}

type Fallible = Rig<Recovering, Fault>;

/// Starts a machine in `Shallow` that fails on `call`, runs the transition
/// `SHALLOW_TO_AUX`, and returns the failure, the trace of the transition and
/// the machine.
fn failing_transition(call: Call) -> (Failure<Fallible>, Vec<Call>, StateMachine<Fallible>) {
    let mut trace = Vec::new();
    let Ok(mut machine) = Uninitialized::new(Fallible::failing_on(call)).try_init(&mut trace)
    else {
        panic!("the initial transition does not call {call:?}");
    };
    assert_eq!(machine.state(), Some(&State::Shallow));
    trace.clear();

    let result = machine.handle(SHALLOW_TO_AUX, &mut trace);

    let Err(failure) = result else {
        panic!("expected a failure, got {result:?}");
    };

    (failure, trace, machine)
}

/// Asserts that the transition that failed on `call` ended in the recovery
/// target, after the calls in `until_failure`.
fn assert_recovered_in_beside(call: Call, until_failure: &[Call]) {
    let (failure, trace, machine) = failing_transition(call);

    let Failure::Execution(failed) = failure else {
        panic!("expected an execution failure, got {failure:?}");
    };
    assert_eq!(
        failed,
        Failed {
            error: Fault(call),
            recovered: true
        }
    );
    let mut expected = until_failure.to_vec();
    expected.extend(beside_entry_trace());
    assert_eq!(trace, expected);
    assert_eq!(machine.state(), Some(&State::Beside));
    assert!(!machine.is_poisoned());
    assert!(machine.termination().is_none());
}

// MARK: Failure at each behavior of a transition

// sotu[verify error.recovery]
#[test]
fn failing_first_exit_leads_to_the_recovery_target_without_the_second_exit() {
    let call = Call::StateExit(State::Shallow);

    assert_recovered_in_beside(call, &[Call::StateEvent(State::Shallow), call]);
}

// sotu[verify error.recovery]
#[test]
fn failing_second_exit_leads_to_the_recovery_target_without_the_effect() {
    let call = Call::CompositeExit(Composite::Outer);

    assert_recovered_in_beside(
        call,
        &[
            Call::StateEvent(State::Shallow),
            Call::StateExit(State::Shallow),
            call,
        ],
    );
}

// sotu[verify error.recovery]
#[test]
fn failing_effect_leads_to_the_recovery_target_without_an_entry_of_the_old_target() {
    let call = Call::Effect(Effect::Taken);

    assert_recovered_in_beside(
        call,
        &[
            Call::StateEvent(State::Shallow),
            Call::StateExit(State::Shallow),
            Call::CompositeExit(Composite::Outer),
            call,
        ],
    );
}

// sotu[verify error.recovery]
#[test]
fn failing_composite_entry_leads_to_the_recovery_target_without_an_exit_of_the_entered_state() {
    let call = Call::CompositeEntry(Composite::Side);

    assert_recovered_in_beside(
        call,
        &[
            Call::StateEvent(State::Shallow),
            Call::StateExit(State::Shallow),
            Call::CompositeExit(Composite::Outer),
            Call::Effect(Effect::Taken),
            call,
        ],
    );
}

// sotu[verify error.recovery]
#[test]
fn failing_leaf_entry_leads_to_the_recovery_target_without_an_exit_of_the_composite_state() {
    let call = Call::StateEntry(State::Aux);

    assert_recovered_in_beside(
        call,
        &[
            Call::StateEvent(State::Shallow),
            Call::StateExit(State::Shallow),
            Call::CompositeExit(Composite::Outer),
            Call::Effect(Effect::Taken),
            Call::CompositeEntry(Composite::Side),
            call,
        ],
    );
}

// MARK: Error and configuration after the recovery

// sotu[verify error.recovery]
#[test]
fn recovery_function_receives_the_error_that_the_call_returns() {
    let call = Call::Effect(Effect::Taken);

    let (failure, _, machine) = failing_transition(call);

    let Failure::Execution(failed) = failure else {
        panic!("expected an execution failure, got {failure:?}");
    };
    assert_eq!(machine.recovered_from(), Some(call));
    assert_eq!(failed.error, Fault(call));
}

// sotu[verify error.recovery]
#[test]
fn recovered_machine_handles_the_next_event_from_the_recovery_target() {
    let call = Call::StateEntry(State::Aux);
    let (_, _, mut machine) = failing_transition(call);
    let mut trace = Vec::new();

    let response = machine.handle(
        [(
            BESIDE,
            Answer::Transition(Destination::State(State::Idle), None),
        )],
        &mut trace,
    );

    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    // The exits of `Inner` and `Outer` show that the machine entered the
    // composite states of the recovery target. No exit of `Side` shows that
    // the failed transition left no active state behind.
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
    assert_eq!(machine.state(), Some(&State::Idle));
}

// MARK: Initial transition and reset

/// The initial target is `Outer`. The recovery function names `Idle`.
struct StartingInOuter;

impl Scenario for StartingInOuter {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::composite(Composite::Outer).with(Effect::Start)
    }

    fn recovery<E: RigError>() -> Option<Target<Rig<Self, E>>> {
        Some(Target::state(State::Idle))
    }
}

/// The calls of the initial transition up to the failing entry of `Deep`, the
/// recovery function and the entry of the recovery target.
fn initial_transition_with_recovery() -> Vec<Call> {
    vec![
        Call::Effect(Effect::Start),
        Call::CompositeEntry(Composite::Outer),
        Call::Effect(Effect::OuterInitial),
        Call::CompositeEntry(Composite::Inner),
        Call::Effect(Effect::InnerInitial),
        Call::StateEntry(State::Deep),
        Call::Recovery,
        Call::StateEntry(State::Idle),
    ]
}

// sotu[verify error.recovery]
#[test]
fn try_init_with_failing_entry_returns_the_error_and_the_machine_in_the_recovery_target() {
    let call = Call::StateEntry(State::Deep);
    let mut trace = Vec::new();

    let result =
        Uninitialized::new(Rig::<StartingInOuter, Fault>::failing_on(call)).try_init(&mut trace);

    let Err(failure) = result else {
        panic!("the machine was set to fail on {call:?}");
    };
    assert_eq!(failure.error, Fault(call));
    assert!(failure.recovered);
    assert_eq!(trace, initial_transition_with_recovery());
    assert_eq!(failure.machine.state(), Some(&State::Idle));
    assert!(!failure.machine.is_poisoned());
    assert_eq!(failure.machine.recovered_from(), Some(call));
}

// sotu[verify error.recovery]
// sotu[verify lifecycle.reset]
#[test]
fn try_reset_with_failing_entry_applies_the_recovery_function_in_the_same_way() {
    let call = Call::StateEntry(State::Deep);
    let mut trace = Vec::new();
    let Ok(mut machine) =
        Uninitialized::new(Rig::<StartingInOuter, Fault>::new()).try_init(&mut trace)
    else {
        panic!("a machine that is not armed initializes");
    };
    assert_eq!(machine.state(), Some(&State::Deep));
    machine.arm(call);
    trace.clear();

    let result = machine.try_reset(&mut trace);

    assert_eq!(
        result,
        Err(Failed {
            error: Fault(call),
            recovered: true
        })
    );
    // `Deep`, `Inner` and `Outer` were active, and none of them is exited.
    assert_eq!(trace, initial_transition_with_recovery());
    assert_eq!(machine.state(), Some(&State::Idle));
    assert!(!machine.is_poisoned());
}

// MARK: Failures that do not recover

// sotu[verify error.recovery]
#[test]
fn failing_handler_does_not_call_the_recovery_function() {
    let call = Call::StateEvent(State::Shallow);
    let mut trace = Vec::new();
    let Ok(mut machine) = Uninitialized::new(Fallible::failing_on(call)).try_init(&mut trace)
    else {
        panic!("the initial transition does not call {call:?}");
    };
    trace.clear();

    let result = machine.handle(SHALLOW_TO_AUX, &mut trace);

    let Err(Failure::Selection { error, event }) = result else {
        panic!("expected a selection failure, got {result:?}");
    };
    assert_eq!(error, Fault(call));
    assert_eq!(event, Event::from(SHALLOW_TO_AUX));
    assert_eq!(trace, vec![call]);
    assert_eq!(machine.recovered_from(), None);
    assert_eq!(machine.state(), Some(&State::Shallow));
}
