//! Tests of the life of the wrapper after the initial transition: the rejection
//! of events, `reset` and `resume`.

use std::vec;
use std::vec::Vec;

use super::rig::{
    Answer, Call, Composite, Destination, Effect, Event, ExitPoint, Fault, Node, Rig, RigError,
    Scenario, State, ToDeep, ToDone, ToExit, ToOuter, ToTerminate,
};
use super::{init, started};
use crate::blocking::{StateMachine, Uninitialized};
use crate::{Failed, Failure, Never, Rejection, Response, Target, Termination};

const IDLE: Node = Node::State(State::Idle);
const DEEP: Node = Node::State(State::Deep);

// MARK: Rejection of events

/// An event that `Idle` and `Deep` would turn into a transition to `Beside` if
/// the machine were active.
const MOVE_TO_BESIDE: [(Node, Answer); 2] = [
    (
        IDLE,
        Answer::Transition(Destination::State(State::Beside), Some(Effect::Taken)),
    ),
    (
        DEEP,
        Answer::Transition(Destination::State(State::Beside), Some(Effect::Taken)),
    ),
];

/// Sends `MOVE_TO_BESIDE` to a machine that has ended and asserts that the
/// event comes back with the reason `Terminated`, that no function ran, and
/// that the machine is still in the same status.
fn assert_ended_machine_rejects_event<S: Scenario>(
    machine: &mut StateMachine<Rig<S, Never>>,
    trace: &mut Vec<Call>,
) {
    let trace_before = trace.clone();

    let result = machine.handle(MOVE_TO_BESIDE, trace);

    let Err(Failure::Rejected { event, reason }) = result else {
        panic!("expected a rejection, got {result:?}");
    };
    assert_eq!(event, Event::from(MOVE_TO_BESIDE));
    assert_eq!(reason, Rejection::Terminated);
    assert_eq!(*trace, trace_before);
    assert_eq!(machine.state(), None);
    assert!(!machine.is_poisoned());
}

// sotu[verify lifecycle.rejection]
#[test]
fn machine_that_completed_rejects_the_event_and_returns_it() {
    let (mut machine, mut trace) = started::<ToDeep>();

    let response = machine.handle(
        [(
            DEEP,
            Answer::Transition(Destination::State(State::Done), None),
        )],
        &mut trace,
    );
    assert!(matches!(response, Ok(Response::Terminated)), "{response:?}");
    assert!(
        matches!(machine.termination(), Some(Termination::Completed)),
        "{:?}",
        machine.termination()
    );

    assert_ended_machine_rejects_event(&mut machine, &mut trace);
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Deep),
            Call::StateExit(State::Deep),
            Call::CompositeExit(Composite::Inner),
            Call::CompositeExit(Composite::Outer),
        ]
    );
    assert!(
        matches!(machine.termination(), Some(Termination::Completed)),
        "{:?}",
        machine.termination()
    );
}

// sotu[verify lifecycle.rejection]
#[test]
fn machine_that_exited_rejects_the_event_and_returns_it() {
    let (mut machine, mut trace) = started::<ToDeep>();

    let response = machine.handle(
        [(DEEP, Answer::Transition(Destination::Exit, None))],
        &mut trace,
    );
    assert!(matches!(response, Ok(Response::Terminated)), "{response:?}");

    assert_ended_machine_rejects_event(&mut machine, &mut trace);
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Deep),
            Call::StateExit(State::Deep),
            Call::CompositeExit(Composite::Inner),
            Call::CompositeExit(Composite::Outer),
        ]
    );
    assert!(
        matches!(machine.termination(), Some(Termination::Exited(_))),
        "{:?}",
        machine.termination()
    );
}

// sotu[verify lifecycle.rejection]
#[test]
fn machine_that_terminated_rejects_the_event_and_returns_it() {
    let (mut machine, mut trace) = started::<ToDeep>();

    let response = machine.handle(
        [(DEEP, Answer::Transition(Destination::Terminate, None))],
        &mut trace,
    );
    assert!(matches!(response, Ok(Response::Terminated)), "{response:?}");

    assert_ended_machine_rejects_event(&mut machine, &mut trace);
    assert_eq!(trace, vec![Call::StateEvent(State::Deep)]);
    assert!(
        matches!(machine.termination(), Some(Termination::Terminated)),
        "{:?}",
        machine.termination()
    );
}

// MARK: Reset

/// The trace of the initial transition of `ToOuter`.
fn outer_initial_trace() -> Vec<Call> {
    vec![
        Call::Effect(Effect::Start),
        Call::CompositeEntry(Composite::Outer),
        Call::Effect(Effect::OuterInitial),
        Call::CompositeEntry(Composite::Inner),
        Call::Effect(Effect::InnerInitial),
        Call::StateEntry(State::Deep),
    ]
}

/// The trace of the initial transition of `ToDeep`.
fn deep_initial_trace() -> Vec<Call> {
    vec![
        Call::Effect(Effect::Start),
        Call::CompositeEntry(Composite::Outer),
        Call::CompositeEntry(Composite::Inner),
        Call::StateEntry(State::Deep),
    ]
}

const DEEP_TO_SHALLOW: [(Node, Answer); 1] = [(
    DEEP,
    Answer::Transition(Destination::State(State::Shallow), None),
)];

const DEEP_TO_BESIDE: [(Node, Answer); 1] = [(
    DEEP,
    Answer::Transition(Destination::State(State::Beside), None),
)];

/// Handles `DEEP_TO_BESIDE` and asserts the trace and the leaf of the
/// transition, which shows that the machine is active in `Deep`.
fn assert_machine_handles_event_in_deep<S: Scenario>(machine: &mut StateMachine<Rig<S, Never>>) {
    let mut trace = Vec::new();

    let response = machine.handle(DEEP_TO_BESIDE, &mut trace);

    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Deep),
            Call::StateExit(State::Deep),
            Call::StateEntry(State::Beside),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Beside));
}

// sotu[verify lifecycle.reset]
#[test]
fn reset_of_an_active_machine_runs_the_initial_transition_without_exit_behaviors() {
    let (mut machine, mut trace) = started::<ToOuter>();
    let response = machine.handle(DEEP_TO_SHALLOW, &mut trace);
    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    assert_eq!(machine.state(), Some(&State::Shallow));
    trace.clear();

    machine.reset(&mut trace);

    // `Shallow` and `Outer` were active, and neither one is exited.
    assert_eq!(trace, outer_initial_trace());
    assert_eq!(machine.state(), Some(&State::Deep));
    assert!(machine.termination().is_none());
    assert!(!machine.is_poisoned());
    assert_machine_handles_event_in_deep(&mut machine);
}

// sotu[verify lifecycle.reset]
#[test]
fn reset_of_a_terminated_machine_starts_it_again_and_clears_the_termination() {
    let (mut machine, mut trace) = started::<ToDeep>();
    let response = machine.handle(
        [(DEEP, Answer::Transition(Destination::Exit, None))],
        &mut trace,
    );
    assert!(matches!(response, Ok(Response::Terminated)), "{response:?}");
    assert!(machine.termination().is_some());
    trace.clear();

    machine.reset(&mut trace);

    assert_eq!(trace, deep_initial_trace());
    assert_eq!(machine.state(), Some(&State::Deep));
    assert!(machine.termination().is_none());
    assert!(!machine.is_poisoned());
    assert_machine_handles_event_in_deep(&mut machine);
}

// sotu[verify lifecycle.reset]
#[test]
fn try_reset_ends_a_machine_again_at_a_top_level_final_state() {
    let (mut machine, mut trace) = init::<ToDone>();
    assert!(matches!(
        machine.termination(),
        Some(Termination::Completed)
    ));
    trace.clear();

    let result = machine.try_reset(&mut trace);

    assert_eq!(result, Ok(()));
    assert_eq!(trace, vec![Call::Effect(Effect::Start)]);
    assert!(
        matches!(machine.termination(), Some(Termination::Completed)),
        "{:?}",
        machine.termination()
    );
    assert_eq!(machine.state(), None);
    assert!(!machine.is_poisoned());
}

// sotu[verify lifecycle.reset]
#[test]
fn try_reset_ends_a_machine_again_at_an_exit_point() {
    let (mut machine, mut trace) = init::<ToExit>();
    assert!(matches!(
        machine.termination(),
        Some(Termination::Exited(ExitPoint::Leave))
    ));
    trace.clear();

    let result = machine.try_reset(&mut trace);

    assert_eq!(result, Ok(()));
    assert_eq!(trace, vec![Call::Effect(Effect::Start)]);
    assert!(
        matches!(
            machine.termination(),
            Some(Termination::Exited(ExitPoint::Leave))
        ),
        "{:?}",
        machine.termination()
    );
    assert_eq!(machine.state(), None);
    assert!(!machine.is_poisoned());
}

// sotu[verify lifecycle.reset]
#[test]
fn try_reset_ends_a_machine_again_at_terminate() {
    let (mut machine, mut trace) = init::<ToTerminate>();
    assert!(matches!(
        machine.termination(),
        Some(Termination::Terminated)
    ));
    trace.clear();

    let result = machine.try_reset(&mut trace);

    assert_eq!(result, Ok(()));
    assert_eq!(trace, vec![Call::Effect(Effect::Start)]);
    assert!(
        matches!(machine.termination(), Some(Termination::Terminated)),
        "{:?}",
        machine.termination()
    );
    assert_eq!(machine.state(), None);
    assert!(!machine.is_poisoned());
}

/// Poisons a machine in `ToDeep` that fails on the exit of `Deep`, makes it
/// stop failing, and returns it with an empty trace.
fn poisoned_machine() -> (StateMachine<Rig<ToDeep, Fault>>, Vec<Call>) {
    let call = Call::StateExit(State::Deep);
    let mut trace = Vec::new();
    let machine = Uninitialized::new(Rig::<ToDeep, Fault>::failing_on(call)).try_init(&mut trace);
    let Ok(mut machine) = machine else {
        panic!("the initial transition does not call {call:?}");
    };

    let result = machine.handle(DEEP_TO_SHALLOW, &mut trace);

    let Err(Failure::Execution(failed)) = result else {
        panic!("expected an execution failure, got {result:?}");
    };
    assert_eq!(
        failed,
        Failed {
            error: Fault(call),
            recovered: false
        }
    );
    assert!(machine.is_poisoned());

    machine.disarm();
    trace.clear();

    (machine, trace)
}

// sotu[verify lifecycle.reset]
#[test]
fn try_reset_of_a_poisoned_machine_starts_it_again() {
    let (mut machine, mut trace) = poisoned_machine();

    let result = machine.try_reset(&mut trace);

    assert_eq!(result, Ok(()));
    assert_eq!(trace, deep_initial_trace());
    assert_eq!(machine.state(), Some(&State::Deep));
    assert!(!machine.is_poisoned());

    let response = machine.handle(DEEP_TO_BESIDE, &mut trace);

    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    assert_eq!(machine.state(), Some(&State::Beside));
}

// sotu[verify lifecycle.reset]
// sotu[verify error.execution]
#[test]
fn failing_entry_in_try_reset_poisons_the_machine_and_a_later_reset_recovers_it() {
    let call = Call::StateEntry(State::Deep);
    let (mut machine, mut trace) = poisoned_machine();
    machine.arm(call);

    let result = machine.try_reset(&mut trace);

    assert_eq!(
        result,
        Err(Failed {
            error: Fault(call),
            recovered: false
        })
    );
    assert_eq!(trace, deep_initial_trace());
    // The engine wrote the leaf before it called its entry behavior.
    assert_eq!(machine.state(), None);
    assert!(machine.is_poisoned());

    machine.disarm();
    trace.clear();

    assert_eq!(machine.try_reset(&mut trace), Ok(()));
    assert_eq!(trace, deep_initial_trace());
    assert_eq!(machine.state(), Some(&State::Deep));
}

// sotu[verify lifecycle.reset]
#[test]
fn failing_effect_in_try_reset_of_an_active_machine_runs_no_entry_behavior() {
    let call = Call::Effect(Effect::Start);
    let mut trace = Vec::new();
    let Ok(mut machine) = Uninitialized::new(Rig::<ToDeep, Fault>::new()).try_init(&mut trace)
    else {
        panic!("a machine that is not armed initializes");
    };
    machine.arm(call);
    trace.clear();

    let result = machine.try_reset(&mut trace);

    assert_eq!(
        result,
        Err(Failed {
            error: Fault(call),
            recovered: false
        })
    );
    assert_eq!(trace, vec![call]);
    assert_eq!(machine.state(), None);
    assert!(machine.is_poisoned());
}

/// The initial leaf is `Idle`, whose completion function answers `Unhandled`.
struct Quiet;

impl Scenario for Quiet {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::state(State::Idle)
    }

    fn completion(node: Node) -> Option<Answer> {
        (node == IDLE).then_some(Answer::Unhandled)
    }
}

// sotu[verify lifecycle.reset]
#[test]
fn failing_completion_function_in_try_reset_leaves_the_machine_active_in_the_entered_leaf() {
    let call = Call::StateCompletion(State::Idle);
    let mut trace = Vec::new();
    let Ok(mut machine) = Uninitialized::new(Rig::<Quiet, Fault>::new()).try_init(&mut trace)
    else {
        panic!("a machine that is not armed initializes");
    };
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
    assert_eq!(trace, vec![Call::StateEntry(State::Idle), call]);
    assert_eq!(machine.state(), Some(&State::Idle));
    assert!(!machine.is_poisoned());
}

// MARK: Data of the machine

#[test]
fn uninitialized_machine_returns_the_data_it_was_built_with() {
    let call = Call::StateEntry(State::Deep);
    let uninitialized = Uninitialized::new(Rig::<ToDeep, Never>::failing_on(call));

    let data = uninitialized.into_inner();

    assert_eq!(data.armed(), Some(call));
}

#[test]
fn terminated_machine_returns_the_data_with_the_changes_made_through_it() {
    let (mut machine, mut trace) = started::<ToDeep>();
    let response = machine.handle(
        [(DEEP, Answer::Transition(Destination::Terminate, None))],
        &mut trace,
    );
    assert!(matches!(response, Ok(Response::Terminated)), "{response:?}");
    machine.arm(Call::StateEntry(State::Idle));

    let data = machine.into_inner();

    assert_eq!(data.armed(), Some(Call::StateEntry(State::Idle)));
}

// MARK: Resume

const DEEP_TO_IDLE: [(Node, Answer); 1] = [(
    DEEP,
    Answer::Transition(Destination::State(State::Idle), Some(Effect::Taken)),
)];

// sotu[verify lifecycle.resume]
#[test]
fn resume_at_a_nested_leaf_runs_the_exit_behaviors_of_the_containing_composite_states() {
    let machine = Uninitialized::new(Rig::<ToDeep, Never>::new());

    let mut machine = machine.resume(State::Deep);

    assert_eq!(machine.state(), Some(&State::Deep));
    assert!(machine.termination().is_none());
    assert!(!machine.is_poisoned());

    let mut trace = Vec::new();
    let response = machine.handle(DEEP_TO_IDLE, &mut trace);

    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    let expected = vec![
        Call::StateEvent(State::Deep),
        Call::StateExit(State::Deep),
        Call::CompositeExit(Composite::Inner),
        Call::CompositeExit(Composite::Outer),
        Call::Effect(Effect::Taken),
        Call::StateEntry(State::Idle),
    ];
    assert_eq!(trace, expected);
    assert_eq!(machine.state(), Some(&State::Idle));

    // A machine that reached `Deep` through its initial transition does the
    // same.
    let (mut reached, mut reached_trace) = started::<ToDeep>();
    let reached_response = reached.handle(DEEP_TO_IDLE, &mut reached_trace);

    assert!(
        matches!(reached_response, Ok(Response::Transitioned)),
        "{reached_response:?}"
    );
    assert_eq!(reached_trace, expected);
    assert_eq!(reached.state(), Some(&State::Idle));
}

// sotu[verify lifecycle.resume]
#[test]
fn resume_at_a_nested_leaf_offers_the_event_to_each_containing_composite_state() {
    let mut machine = Uninitialized::new(Rig::<ToDeep, Never>::new()).resume(State::Deep);
    let mut trace = Vec::new();

    let response = machine.handle(
        [(Node::Composite(Composite::Outer), Answer::Handled)],
        &mut trace,
    );

    assert!(matches!(response, Ok(Response::Consumed)), "{response:?}");
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Deep),
            Call::CompositeEvent(Composite::Inner),
            Call::CompositeEvent(Composite::Outer),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Deep));
}
