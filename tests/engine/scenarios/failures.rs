//! Tests of the failure of a function during a step or during the initial
//! transition.

use std::vec;
use std::vec::Vec;

use super::{StateMachine, Uninitialized};
use crate::machine::{
    Answer, Call, Choice, Composite, Destination, Effect, Event, Fault, Node, Rig, Scenario, State,
    ToChoice, ToDeep, ToIdle,
};
use sotu::{Failed, Failure, Response};

const DEEP: Node = Node::State(State::Deep);
const OUTER: Node = Node::Composite(Composite::Outer);

/// Initializes a machine that fails on `call` and returns it with an empty
/// trace. The call must not occur during the initial transition.
fn started_failing<S: Scenario>(call: Call) -> (StateMachine<Rig<S, Fault>>, Vec<Call>) {
    let mut trace = Vec::new();
    let machine = Uninitialized::new(Rig::failing_on(call)).try_init(&mut trace);
    let Ok(machine) = machine else {
        panic!("the initial transition does not call {call:?}");
    };

    trace.clear();

    (machine, trace)
}

// MARK: Failure during the initial transition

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

// MARK: Failure during selection

const OUTER_HANDLES: [(Node, Answer); 1] = [(OUTER, Answer::Handled)];
const DEEP_TO_BESIDE: [(Node, Answer); 1] = [(
    DEEP,
    Answer::Transition(Destination::State(State::Beside), None),
)];

// sotu[verify error.selection]
#[test]
fn failing_handler_of_the_leaf_calls_no_composite_handler_and_keeps_the_leaf() {
    let call = Call::StateEvent(State::Deep);
    let (mut machine, mut trace) = started_failing::<ToDeep>(call);

    let result = machine.handle(OUTER_HANDLES, &mut trace);

    let Err(Failure::Selection { error, event }) = result else {
        panic!("expected a selection failure, got {result:?}");
    };
    assert_eq!(error, Fault(call));
    assert_eq!(event, Event::from(OUTER_HANDLES));
    assert_eq!(trace, vec![call]);
    assert_eq!(machine.state(), Some(&State::Deep));
    assert!(!machine.is_poisoned());

    // The next event is handled in the same way as in a machine that never
    // failed: the transition leaves `Deep`, which is the unchanged leaf.
    machine.disarm();
    trace.clear();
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

// MARK: Failure during execution

const IDLE_TO_AUX: [(Node, Answer); 1] = [(
    Node::State(State::Idle),
    Answer::Transition(Destination::State(State::Aux), None),
)];

/// The transition from `Aux` in `Side` to `Shallow` in `Outer` exits two
/// states, runs one effect and enters two states.
const AUX_TO_SHALLOW: [(Node, Answer); 1] = [(
    Node::State(State::Aux),
    Answer::Transition(Destination::State(State::Shallow), Some(Effect::Taken)),
)];

/// Moves a machine that fails on `call` from `Idle` to `Aux`, runs the
/// transition `AUX_TO_SHALLOW`, and returns the failure with the trace of the
/// transition and the machine. The call must not occur before the transition.
fn failing_leaving_side(
    call: Call,
) -> (Failed<Fault>, Vec<Call>, StateMachine<Rig<ToIdle, Fault>>) {
    let (mut machine, mut trace) = started_failing::<ToIdle>(call);

    let response = machine.handle(IDLE_TO_AUX, &mut trace);
    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    assert_eq!(machine.state(), Some(&State::Aux));
    trace.clear();

    let result = machine.handle(AUX_TO_SHALLOW, &mut trace);

    let Err(Failure::Execution(failed)) = result else {
        panic!("expected an execution failure, got {result:?}");
    };

    (failed, trace, machine)
}

fn assert_poisoned<S: Scenario>(machine: &StateMachine<Rig<S, Fault>>) {
    assert_eq!(machine.state(), None);
    assert!(machine.is_poisoned());
}

// sotu[verify error.execution]
#[test]
fn failure_of_the_first_exit_stops_the_step_before_the_second_exit() {
    let call = Call::StateExit(State::Aux);
    let (failed, trace, machine) = failing_leaving_side(call);

    assert_eq!(
        failed,
        Failed {
            error: Fault(call),
            recovered: false
        }
    );
    assert_eq!(trace, vec![Call::StateEvent(State::Aux), call]);
    assert_poisoned(&machine);
}

// sotu[verify error.execution]
#[test]
fn failure_of_the_second_exit_stops_the_step_before_the_effect() {
    let call = Call::CompositeExit(Composite::Side);
    let (failed, trace, machine) = failing_leaving_side(call);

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
            Call::StateEvent(State::Aux),
            Call::StateExit(State::Aux),
            call
        ]
    );
    assert_poisoned(&machine);
}

// sotu[verify error.execution]
#[test]
fn failure_of_the_effect_stops_the_step_before_the_first_entry() {
    let call = Call::Effect(Effect::Taken);
    let (failed, trace, machine) = failing_leaving_side(call);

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
            Call::StateEvent(State::Aux),
            Call::StateExit(State::Aux),
            Call::CompositeExit(Composite::Side),
            call,
        ]
    );
    assert_poisoned(&machine);
}

// sotu[verify error.execution]
#[test]
fn failure_of_the_first_entry_stops_the_step_before_the_second_entry() {
    let call = Call::CompositeEntry(Composite::Outer);
    let (failed, trace, machine) = failing_leaving_side(call);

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
            Call::StateEvent(State::Aux),
            Call::StateExit(State::Aux),
            Call::CompositeExit(Composite::Side),
            Call::Effect(Effect::Taken),
            call,
        ]
    );
    assert_poisoned(&machine);
}

// sotu[verify error.execution]
#[test]
fn failure_of_the_second_entry_removes_the_leaf_that_the_engine_wrote() {
    let call = Call::StateEntry(State::Shallow);
    let (failed, trace, machine) = failing_leaving_side(call);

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
            Call::StateEvent(State::Aux),
            Call::StateExit(State::Aux),
            Call::CompositeExit(Composite::Side),
            Call::Effect(Effect::Taken),
            Call::CompositeEntry(Composite::Outer),
            call,
        ]
    );
    assert_poisoned(&machine);
}
