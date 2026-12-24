//! Tests of the three ways in which a root machine ends: a final state in the
//! top region, an exit point and the terminate pseudostate.
//!
//! Each test checks the trace, the response, the termination and the
//! configuration. A terminated machine has no state and is not poisoned.

use std::vec;
use std::vec::Vec;

use super::rig::{
    Answer, Call, Composite, Destination, Effect, ExitPoint, Fault, Node, Rig, RigError, Scenario,
    State, ToDeep, ToExit, ToTerminate,
};
use super::{init, started};
use crate::blocking::{StateMachine, Uninitialized};
use crate::{Failed, Failure, Response, Target, Termination};

const IDLE: Node = Node::State(State::Idle);
const DEEP: Node = Node::State(State::Deep);

// MARK: Final state in the top region

// sotu[verify vp.deferred-storage]
// uml[verify sm.trans.termination-on-completion]
// uml[verify sm.core.stable-vertices]
// uml[verify sm.meta.final-state-no-exit-behavior]
#[test]
fn transition_from_a_nested_leaf_to_a_top_level_final_state_completes_the_machine() {
    let (mut machine, mut trace) = started::<ToDeep>();

    let response = machine.handle(
        [(
            DEEP,
            Answer::Transition(Destination::State(State::Done), Some(Effect::Taken)),
        )],
        &mut trace,
    );

    assert!(matches!(response, Ok(Response::Terminated)), "{response:?}");
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Deep),
            Call::StateExit(State::Deep),
            Call::CompositeExit(Composite::Inner),
            Call::CompositeExit(Composite::Outer),
            Call::Effect(Effect::Taken),
        ]
    );
    assert!(
        matches!(machine.termination(), Some(Termination::Completed)),
        "{:?}",
        machine.termination()
    );
    assert_eq!(machine.state(), None);
    assert!(!machine.is_poisoned());
}

/// The initial leaf is `Idle`. Its completion function goes to the final state
/// `Done`.
struct IdleCompletesToDone;

impl Scenario for IdleCompletesToDone {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::state(State::Idle)
    }

    fn completion(node: Node) -> Option<Answer> {
        (node == IDLE).then_some(Answer::Transition(Destination::State(State::Done), None))
    }
}

// uml[verify sm.trans.termination-on-completion]
// uml[verify sm.trans.completion-simple-state]
#[test]
fn completion_transition_to_a_top_level_final_state_completes_the_machine_in_init() {
    let (machine, trace) = init::<IdleCompletesToDone>();

    assert_eq!(
        trace,
        vec![
            Call::StateEntry(State::Idle),
            Call::StateCompletion(State::Idle),
            Call::StateExit(State::Idle),
        ]
    );
    assert!(
        matches!(machine.termination(), Some(Termination::Completed)),
        "{:?}",
        machine.termination()
    );
    assert_eq!(machine.state(), None);
    assert!(!machine.is_poisoned());
}

// MARK: Terminate

/// The event that moves `Deep` to the terminate pseudostate with an effect.
const DEEP_TO_TERMINATE: [(Node, Answer); 1] = [(
    DEEP,
    Answer::Transition(Destination::Terminate, Some(Effect::Taken)),
)];

// sotu[verify root.terminate]
// uml[verify sm.pseudo.terminate-ends-machine]
// uml[verify sm.core.transitive-vertices]
#[test]
fn transition_to_terminate_runs_the_effect_and_no_exit_behavior() {
    let (mut machine, mut trace) = started::<ToDeep>();

    let response = machine.handle(DEEP_TO_TERMINATE, &mut trace);

    assert!(matches!(response, Ok(Response::Terminated)), "{response:?}");
    assert_eq!(
        trace,
        vec![Call::StateEvent(State::Deep), Call::Effect(Effect::Taken)]
    );
    assert!(
        matches!(machine.termination(), Some(Termination::Terminated)),
        "{:?}",
        machine.termination()
    );
    assert_eq!(machine.state(), None);
    assert!(!machine.is_poisoned());
}

// sotu[verify root.terminate]
// uml[verify sm.pseudo.terminate-ends-machine]
#[test]
fn initial_transition_to_terminate_runs_its_effect_and_ends_the_machine() {
    let (machine, trace) = init::<ToTerminate>();

    assert_eq!(trace, vec![Call::Effect(Effect::Start)]);
    assert!(
        matches!(machine.termination(), Some(Termination::Terminated)),
        "{:?}",
        machine.termination()
    );
    assert_eq!(machine.state(), None);
    assert!(!machine.is_poisoned());
}

/// The initial leaf is `Idle`. Its completion function goes to the terminate
/// pseudostate with an effect.
struct IdleCompletesToTerminate;

impl Scenario for IdleCompletesToTerminate {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::state(State::Idle)
    }

    fn completion(node: Node) -> Option<Answer> {
        (node == IDLE).then_some(Answer::Transition(
            Destination::Terminate,
            Some(Effect::Taken),
        ))
    }
}

// sotu[verify root.terminate]
// uml[verify sm.pseudo.terminate-ends-machine]
#[test]
fn completion_transition_to_terminate_runs_no_exit_behavior_in_init() {
    let (machine, trace) = init::<IdleCompletesToTerminate>();

    assert_eq!(
        trace,
        vec![
            Call::StateEntry(State::Idle),
            Call::StateCompletion(State::Idle),
            Call::Effect(Effect::Taken),
        ]
    );
    assert!(
        matches!(machine.termination(), Some(Termination::Terminated)),
        "{:?}",
        machine.termination()
    );
    assert_eq!(machine.state(), None);
}

// sotu[verify root.terminate]
// sotu[verify error.execution]
#[test]
fn failing_effect_of_a_transition_to_terminate_poisons_the_machine_without_termination() {
    let call = Call::Effect(Effect::Taken);
    let mut trace = Vec::new();
    let machine = Uninitialized::new(Rig::<ToDeep, Fault>::failing_on(call)).try_init(&mut trace);
    let Ok(mut machine) = machine else {
        panic!("the initial transition does not call {call:?}");
    };

    trace.clear();

    let result = machine.handle(DEEP_TO_TERMINATE, &mut trace);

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
    assert_eq!(trace, vec![Call::StateEvent(State::Deep), call]);
    assert!(machine.termination().is_none());
    assert!(machine.is_poisoned());
}

// MARK: Exit point

/// The event that moves `Deep` to the exit point with an effect.
const DEEP_TO_EXIT: [(Node, Answer); 1] = [(
    DEEP,
    Answer::Transition(Destination::Exit, Some(Effect::Taken)),
)];

// sotu[verify root.exit-point]
// uml[verify sm.core.transitive-vertices]
#[test]
fn transition_to_an_exit_point_exits_every_state_before_the_effect_and_ends_the_machine() {
    let (mut machine, mut trace) = started::<ToDeep>();

    let response = machine.handle(DEEP_TO_EXIT, &mut trace);

    assert!(matches!(response, Ok(Response::Terminated)), "{response:?}");
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Deep),
            Call::StateExit(State::Deep),
            Call::CompositeExit(Composite::Inner),
            Call::CompositeExit(Composite::Outer),
            Call::Effect(Effect::Taken),
        ]
    );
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

// sotu[verify root.exit-point]
#[test]
fn initial_transition_to_an_exit_point_runs_its_effect_and_ends_the_machine() {
    let (machine, trace) = init::<ToExit>();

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

/// The initial leaf is `Idle`. Its completion function goes to the exit point
/// with an effect.
struct IdleCompletesToExit;

impl Scenario for IdleCompletesToExit {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::state(State::Idle)
    }

    fn completion(node: Node) -> Option<Answer> {
        (node == IDLE).then_some(Answer::Transition(Destination::Exit, Some(Effect::Taken)))
    }
}

// sotu[verify root.exit-point]
#[test]
fn completion_transition_to_an_exit_point_ends_the_machine_in_init() {
    let (machine, trace) = init::<IdleCompletesToExit>();

    assert_eq!(
        trace,
        vec![
            Call::StateEntry(State::Idle),
            Call::StateCompletion(State::Idle),
            Call::StateExit(State::Idle),
            Call::Effect(Effect::Taken),
        ]
    );
    assert!(
        matches!(
            machine.termination(),
            Some(Termination::Exited(ExitPoint::Leave))
        ),
        "{:?}",
        machine.termination()
    );
    assert_eq!(machine.state(), None);
}

/// Runs the transition from `Deep` to the exit point in a machine that fails
/// on `call`, and returns the failure with the trace and the machine.
fn failing_exit(call: Call) -> (Failed<Fault>, Vec<Call>, StateMachine<Rig<ToDeep, Fault>>) {
    let mut trace = Vec::new();
    let machine = Uninitialized::new(Rig::<ToDeep, Fault>::failing_on(call)).try_init(&mut trace);
    let Ok(mut machine) = machine else {
        panic!("the initial transition does not call {call:?}");
    };

    trace.clear();

    let result = machine.handle(DEEP_TO_EXIT, &mut trace);

    let Err(Failure::Execution(failed)) = result else {
        panic!("expected an execution failure, got {result:?}");
    };

    (failed, trace, machine)
}

// sotu[verify root.exit-point]
// sotu[verify error.execution]
#[test]
fn failing_exit_behavior_on_the_way_to_an_exit_point_poisons_the_machine_without_termination() {
    let call = Call::CompositeExit(Composite::Inner);
    let (failed, trace, machine) = failing_exit(call);

    assert_eq!(
        failed,
        Failed {
            error: Fault(call),
            recovered: false
        }
    );
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Deep),
            Call::StateExit(State::Deep),
            call
        ]
    );
    assert!(machine.termination().is_none());
    assert!(machine.is_poisoned());
}

// sotu[verify root.exit-point]
// sotu[verify error.execution]
#[test]
fn failing_effect_of_a_transition_to_an_exit_point_poisons_the_machine_without_termination() {
    let call = Call::Effect(Effect::Taken);
    let (failed, trace, machine) = failing_exit(call);

    assert_eq!(
        failed,
        Failed {
            error: Fault(call),
            recovered: false
        }
    );
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Deep),
            Call::StateExit(State::Deep),
            Call::CompositeExit(Composite::Inner),
            Call::CompositeExit(Composite::Outer),
            call,
        ]
    );
    assert!(machine.termination().is_none());
    assert!(machine.is_poisoned());
}

/// The initial target is `Outer`. The initial transition of `Outer` goes to the
/// exit point with an effect.
struct OuterInitialExits;

impl Scenario for OuterInitialExits {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::composite(Composite::Outer)
    }

    fn composite_initial<E: RigError>(_composite: Composite) -> Option<Target<Rig<Self, E>>> {
        Some(Target::exit(ExitPoint::Leave).with(Effect::OuterInitial))
    }
}

// sotu[verify root.exit-point]
#[test]
fn exit_point_in_an_initial_transition_exits_the_composite_state_that_was_entered_first() {
    let (machine, trace) = init::<OuterInitialExits>();

    assert_eq!(
        trace,
        vec![
            Call::CompositeEntry(Composite::Outer),
            Call::CompositeExit(Composite::Outer),
            Call::Effect(Effect::OuterInitial),
        ]
    );
    assert!(
        matches!(
            machine.termination(),
            Some(Termination::Exited(ExitPoint::Leave))
        ),
        "{:?}",
        machine.termination()
    );
    assert_eq!(machine.state(), None);
}
