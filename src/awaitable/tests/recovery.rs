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
    Answer, Call, Composite, Destination, Effect, Event, ExitPoint, Fault, Node, Rig, RigError,
    Scenario, State,
};
use super::{StateMachine, Uninitialized};
use crate::{Failed, Failure, Response, Target, Termination};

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

type Fallible<S = Recovering> = Rig<S, Fault>;

/// Starts `rig` in `Shallow`, runs the transition `SHALLOW_TO_AUX`, and
/// returns the failure, the trace of the transition and the machine. The
/// initial transition must not fail.
fn run_failing_transition<S: Scenario>(
    rig: Fallible<S>,
) -> (Failure<Fallible<S>>, Vec<Call>, StateMachine<Fallible<S>>) {
    let mut trace = Vec::new();
    let Ok(mut machine) = Uninitialized::new(rig).try_init(&mut trace) else {
        panic!("the initial transition must not fail");
    };
    assert_eq!(machine.state(), Some(&State::Shallow));
    trace.clear();

    let result = machine.handle(SHALLOW_TO_AUX, &mut trace);

    let Err(failure) = result else {
        panic!("expected a failure, got {result:?}");
    };

    (failure, trace, machine)
}

/// Runs the transition `SHALLOW_TO_AUX` of a machine that fails on `call`.
fn failing_transition(call: Call) -> (Failure<Fallible>, Vec<Call>, StateMachine<Fallible>) {
    run_failing_transition(Fallible::failing_on(call))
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

// MARK: Failure while entering the recovery target

/// Runs the transition `SHALLOW_TO_AUX` of a machine that fails on `Taken`, and
/// then on `second` in the transition to the recovery target. Asserts the
/// failure and returns the trace and the poisoned machine.
fn failing_recovery_target(second: Call) -> (Vec<Call>, StateMachine<Fallible>) {
    let first = Call::Effect(Effect::Taken);
    let rig = Fallible::failing_on(first).and_on(second);

    let (failure, trace, machine) = run_failing_transition(rig);

    let Failure::Execution(failed) = failure else {
        panic!("expected an execution failure, got {failure:?}");
    };
    assert_eq!(
        failed,
        Failed {
            error: Fault(second),
            recovered: false
        }
    );
    assert_eq!(machine.recovered_from(), Some(first));
    assert_eq!(machine.state(), None);
    assert!(machine.is_poisoned());
    assert!(machine.termination().is_none());

    (trace, machine)
}

// sotu[verify error.recovery]
#[test]
fn failing_entry_of_the_recovery_target_poisons_the_machine_and_reports_its_error() {
    let second = Call::StateEntry(State::Beside);

    let (trace, _) = failing_recovery_target(second);

    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Shallow),
            Call::StateExit(State::Shallow),
            Call::CompositeExit(Composite::Outer),
            Call::Effect(Effect::Taken),
            Call::Recovery,
            Call::Effect(Effect::Start),
            Call::CompositeEntry(Composite::Outer),
            Call::CompositeEntry(Composite::Inner),
            second,
        ]
    );
}

// sotu[verify error.recovery]
#[test]
fn failing_effect_of_the_recovery_target_poisons_the_machine_before_any_entry() {
    let second = Call::Effect(Effect::Start);

    let (trace, _) = failing_recovery_target(second);

    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Shallow),
            Call::StateExit(State::Shallow),
            Call::CompositeExit(Composite::Outer),
            Call::Effect(Effect::Taken),
            Call::Recovery,
            second,
        ]
    );
}

// sotu[verify lifecycle.reset]
#[test]
fn try_reset_of_a_poisoned_machine_with_a_recovery_function_runs_only_the_initial_transition() {
    let (_, mut machine) = failing_recovery_target(Call::StateEntry(State::Beside));
    machine.disarm();
    let mut trace = Vec::new();

    let result = machine.try_reset(&mut trace);

    assert_eq!(result, Ok(()));
    // The recovery function does not run, because the reset does not fail.
    assert_eq!(
        trace,
        vec![
            Call::CompositeEntry(Composite::Outer),
            Call::StateEntry(State::Shallow),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Shallow));
    assert!(!machine.is_poisoned());
}

// MARK: Completion events of the recovery target

/// Like [`Recovering`], and the completion function of `Beside` answers
/// `Unhandled`.
struct Completing;

impl Scenario for Completing {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::state(State::Shallow)
    }

    fn recovery<E: RigError>() -> Option<Target<Rig<Self, E>>> {
        Some(Target::state(State::Beside).with(Effect::Start))
    }

    fn completion(node: Node) -> Option<Answer> {
        (node == BESIDE).then_some(Answer::Unhandled)
    }
}

/// Like [`Recovering`], and the completion function of `Beside` selects a
/// transition to `Idle`.
struct Chaining;

impl Scenario for Chaining {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::state(State::Shallow)
    }

    fn recovery<E: RigError>() -> Option<Target<Rig<Self, E>>> {
        Some(Target::state(State::Beside).with(Effect::Start))
    }

    fn completion(node: Node) -> Option<Answer> {
        (node == BESIDE).then_some(Answer::Transition(Destination::State(State::Idle), None))
    }
}

// sotu[verify error.recovery]
#[test]
fn recovery_target_raises_its_completion_event_after_its_entry_behavior() {
    let call = Call::Effect(Effect::Taken);

    let (failure, trace, machine) =
        run_failing_transition(Fallible::<Completing>::failing_on(call));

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
    let mut expected = vec![
        Call::StateEvent(State::Shallow),
        Call::StateExit(State::Shallow),
        Call::CompositeExit(Composite::Outer),
        call,
    ];
    expected.extend(beside_entry_trace());
    expected.push(Call::StateCompletion(State::Beside));
    assert_eq!(trace, expected);
    assert_eq!(machine.state(), Some(&State::Beside));
}

// sotu[verify error.recovery]
#[test]
fn completion_transition_of_the_recovery_target_runs_before_the_call_returns() {
    let call = Call::Effect(Effect::Taken);

    let (failure, trace, machine) = run_failing_transition(Fallible::<Chaining>::failing_on(call));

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
    let mut expected = vec![
        Call::StateEvent(State::Shallow),
        Call::StateExit(State::Shallow),
        Call::CompositeExit(Composite::Outer),
        call,
    ];
    expected.extend(beside_entry_trace());
    expected.extend([
        Call::StateCompletion(State::Beside),
        Call::StateExit(State::Beside),
        Call::CompositeExit(Composite::Inner),
        Call::CompositeExit(Composite::Outer),
        Call::StateEntry(State::Idle),
    ]);
    assert_eq!(trace, expected);
    assert_eq!(machine.state(), Some(&State::Idle));
}

// sotu[verify error.completion]
// sotu[verify error.recovery]
#[test]
fn failing_completion_function_of_the_recovery_target_is_reported_in_place_of_the_error() {
    let first = Call::Effect(Effect::Taken);
    let second = Call::StateCompletion(State::Beside);
    let rig = Fallible::<Completing>::failing_on(first).and_on(second);

    let (failure, trace, machine) = run_failing_transition(rig);

    let Failure::Completion { error } = failure else {
        panic!("expected a completion failure, got {failure:?}");
    };
    assert_eq!(error, Fault(second));
    let mut expected = vec![
        Call::StateEvent(State::Shallow),
        Call::StateExit(State::Shallow),
        Call::CompositeExit(Composite::Outer),
        first,
    ];
    expected.extend(beside_entry_trace());
    expected.push(second);
    assert_eq!(trace, expected);
    // The recovery target is entered, and the completion event is consumed.
    assert_eq!(machine.state(), Some(&State::Beside));
    assert!(!machine.is_poisoned());
}

// sotu[verify error.completion]
// sotu[verify error.recovery]
#[test]
fn try_init_with_failing_completion_function_of_the_recovery_target_returns_an_active_machine() {
    let first = Call::StateEntry(State::Shallow);
    let second = Call::StateCompletion(State::Beside);
    let rig = Fallible::<Completing>::failing_on(first).and_on(second);
    let mut trace = Vec::new();

    let result = Uninitialized::new(rig).try_init(&mut trace);

    let Err(failure) = result else {
        panic!("the machine was set to fail on {first:?}");
    };
    assert_eq!(failure.error, Fault(second));
    assert!(failure.recovered);
    let mut expected = vec![Call::CompositeEntry(Composite::Outer), first];
    expected.extend(beside_entry_trace());
    expected.push(second);
    assert_eq!(trace, expected);
    assert_eq!(failure.machine.state(), Some(&State::Beside));
}
