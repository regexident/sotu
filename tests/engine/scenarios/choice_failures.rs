//! Tests of a choice function that fails.
//!
//! A choice function runs during a transition, so its failure is a failure
//! during the execution of the transition. The trace ends with the choice, and
//! the machine is poisoned unless the machine has a recovery function.

use std::vec;
use std::vec::Vec;

use super::rig::{
    Answer, Call, Choice, Composite, Destination, Effect, Fault, Node, Rig, RigError, Scenario,
    State, ToChoice,
};
use crate::blocking::{StateMachine, Uninitialized};
use crate::{Failed, Failure, Rejection, Response, Target};

const DEEP: Node = Node::State(State::Deep);

/// The event that moves `Deep` to the choice `InInner` with the effect `Taken`.
const DEEP_TO_INNER_CHOICE: [(Node, Answer); 1] = [(
    DEEP,
    Answer::Transition(Destination::Choice(Choice::InInner), Some(Effect::Taken)),
)];

/// The call of the choice function that the tests of this file let fail.
const FAILING_CHOICE: Call = Call::Choice(Choice::InInner);

/// The initial leaf is `Deep`. The choice `InInner` goes to `Beside`. The
/// machine has no recovery function.
struct Unrecovering;

impl Scenario for Unrecovering {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::state(State::Deep)
    }

    fn choice<E: RigError>(_choice: Choice, _performed: Option<Effect>) -> Target<Rig<Self, E>> {
        Target::state(State::Beside).with(Effect::Chosen)
    }
}

/// The initial leaf is `Deep`. The choice `InInner` goes to `Beside`. The
/// recovery function names `Idle` with the effect `Start`.
struct Recovering;

impl Scenario for Recovering {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::state(State::Deep)
    }

    fn choice<E: RigError>(_choice: Choice, _performed: Option<Effect>) -> Target<Rig<Self, E>> {
        Target::state(State::Beside).with(Effect::Chosen)
    }

    fn recovery<E: RigError>() -> Option<Target<Rig<Self, E>>> {
        Some(Target::state(State::Idle).with(Effect::Start))
    }
}

/// Starts a machine that fails on the choice function in `Deep`, and returns it
/// with an empty trace.
fn started_failing<S: Scenario>() -> (StateMachine<Rig<S, Fault>>, Vec<Call>) {
    let mut trace = Vec::new();
    let Ok(machine) =
        Uninitialized::new(Rig::<S, Fault>::failing_on(FAILING_CHOICE)).try_init(&mut trace)
    else {
        panic!("the initial transition does not call the choice function");
    };

    trace.clear();

    (machine, trace)
}

// sotu[verify error.execution]
#[test]
fn failing_choice_function_stops_the_step_and_poisons_the_machine() {
    let (mut machine, mut trace) = started_failing::<Unrecovering>();

    let result = machine.handle(DEEP_TO_INNER_CHOICE, &mut trace);

    let Err(Failure::Execution(failed)) = result else {
        panic!("expected an execution failure, got {result:?}");
    };
    assert_eq!(
        failed,
        Failed {
            error: Fault(FAILING_CHOICE),
            recovered: false
        }
    );
    // The trace ends with the choice: neither the exit of `Inner` nor the
    // second effect nor an entry ran.
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Deep),
            Call::StateExit(State::Deep),
            Call::Effect(Effect::Taken),
            FAILING_CHOICE,
        ]
    );
    assert_eq!(machine.state(), None);
    assert!(machine.is_poisoned());
}

// sotu[verify error.execution]
#[test]
fn machine_that_a_failing_choice_function_poisoned_rejects_events_until_reset() {
    let (mut machine, mut trace) = started_failing::<Unrecovering>();
    let result = machine.handle(DEEP_TO_INNER_CHOICE, &mut trace);
    assert!(matches!(result, Err(Failure::Execution(_))), "{result:?}");
    trace.clear();

    let rejected = machine.handle(DEEP_TO_INNER_CHOICE, &mut trace);

    let Err(Failure::Rejected { reason, .. }) = rejected else {
        panic!("expected a rejection, got {rejected:?}");
    };
    assert_eq!(reason, Rejection::Poisoned);
    assert_eq!(trace, vec![]);

    machine.disarm();
    assert_eq!(machine.try_reset(&mut trace), Ok(()));

    assert_eq!(
        trace,
        vec![
            Call::CompositeEntry(Composite::Outer),
            Call::CompositeEntry(Composite::Inner),
            Call::StateEntry(State::Deep),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Deep));
    let response = machine.handle(DEEP_TO_INNER_CHOICE, &mut trace);
    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    assert_eq!(machine.state(), Some(&State::Beside));
}

// sotu[verify error.recovery]
#[test]
fn failing_choice_function_leads_to_the_recovery_target() {
    let (mut machine, mut trace) = started_failing::<Recovering>();

    let result = machine.handle(DEEP_TO_INNER_CHOICE, &mut trace);

    let Err(Failure::Execution(failed)) = result else {
        panic!("expected an execution failure, got {result:?}");
    };
    assert_eq!(
        failed,
        Failed {
            error: Fault(FAILING_CHOICE),
            recovered: true
        }
    );
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Deep),
            Call::StateExit(State::Deep),
            Call::Effect(Effect::Taken),
            FAILING_CHOICE,
            Call::Recovery,
            Call::Effect(Effect::Start),
            Call::StateEntry(State::Idle),
        ]
    );
    assert_eq!(machine.recovered_from(), Some(FAILING_CHOICE));
    assert_eq!(machine.state(), Some(&State::Idle));
    assert!(!machine.is_poisoned());
}

// sotu[verify error.execution]
#[test]
fn failing_choice_function_of_the_initial_transition_poisons_the_machine() {
    let mut trace = Vec::new();
    let call = Call::Choice(Choice::Pick);

    let result = Uninitialized::new(Rig::<ToChoice, Fault>::failing_on(call)).try_init(&mut trace);

    let Err(failure) = result else {
        panic!("the machine was set to fail on {call:?}");
    };
    assert_eq!(trace, vec![Call::Effect(Effect::Start), call]);
    assert_eq!(failure.error, Fault(call));
    assert!(!failure.recovered);
    assert_eq!(failure.machine.state(), None);
    assert!(failure.machine.is_poisoned());
}
