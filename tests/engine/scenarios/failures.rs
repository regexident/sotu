//! Tests of the failure of a function during a step or during the initial
//! transition, and of a machine that has no configuration.

use std::vec;
use std::vec::Vec;

use super::{StateMachine, Uninitialized};
use crate::machine::{
    Answer, Call, Choice, Composite, Destination, Effect, Event, Fault, Node, Rig, Scenario, State,
    ToChoice, ToDeep, ToIdle, ToOuter,
};
use sotu::{Failed, Failure, Rejection, Response};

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

#[test]
fn failing_handler_of_the_leaf_returns_the_event_and_keeps_the_configuration() {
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
}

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

// sotu[verify error.selection]
#[test]
fn failing_handler_of_a_composite_state_stops_selection_and_the_machine_stays_active() {
    let call = Call::CompositeEvent(Composite::Inner);
    let (mut machine, mut trace) = started_failing::<ToDeep>(call);

    let result = machine.handle(OUTER_HANDLES, &mut trace);

    let Err(Failure::Selection { error, event }) = result else {
        panic!("expected a selection failure, got {result:?}");
    };
    assert_eq!(error, Fault(call));
    assert_eq!(event, Event::from(OUTER_HANDLES));
    assert_eq!(trace, vec![Call::StateEvent(State::Deep), call]);
    assert_eq!(machine.state(), Some(&State::Deep));

    // The configuration is unchanged, so the same event can run again.
    machine.disarm();
    trace.clear();
    let response = machine.handle(OUTER_HANDLES, &mut trace);

    assert!(matches!(response, Ok(Response::Consumed)), "{response:?}");
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Deep),
            Call::CompositeEvent(Composite::Inner),
            Call::CompositeEvent(Composite::Outer),
        ]
    );
}

// MARK: Failure during execution

const DEEP_TO_IDLE: [(Node, Answer); 1] = [(
    DEEP,
    Answer::Transition(Destination::State(State::Idle), Some(Effect::Taken)),
)];

/// Runs a transition from `Deep` to `Idle` that fails on `call`, and returns
/// the failure with the trace of the transition and the machine.
fn failing_transition(call: Call) -> (Failed<Fault>, Vec<Call>, StateMachine<Rig<ToDeep, Fault>>) {
    let (mut machine, mut trace) = started_failing::<ToDeep>(call);

    let result = machine.handle(DEEP_TO_IDLE, &mut trace);

    let Err(Failure::Execution(failed)) = result else {
        panic!("expected an execution failure, got {result:?}");
    };

    (failed, trace, machine)
}

#[test]
fn failing_exit_of_the_leaf_stops_the_transition_and_poisons_the_machine() {
    let call = Call::StateExit(State::Deep);
    let (failed, trace, machine) = failing_transition(call);

    assert_eq!(
        failed,
        Failed {
            error: Fault(call),
            recovered: false
        }
    );
    assert_eq!(trace, vec![Call::StateEvent(State::Deep), call]);
    assert_eq!(machine.state(), None);
    assert!(machine.is_poisoned());
}

#[test]
fn failing_exit_of_a_composite_state_runs_no_further_exit_and_no_effect() {
    let call = Call::CompositeExit(Composite::Inner);
    let (failed, trace, machine) = failing_transition(call);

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
            call,
        ]
    );
    assert!(machine.is_poisoned());
}

#[test]
fn failing_effect_runs_no_entry_behavior() {
    let call = Call::Effect(Effect::Taken);
    let (failed, trace, machine) = failing_transition(call);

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
    assert!(machine.is_poisoned());
}

#[test]
fn failing_entry_of_the_new_leaf_leaves_the_machine_without_a_configuration() {
    let call = Call::StateEntry(State::Idle);
    let (failed, trace, machine) = failing_transition(call);

    assert_eq!(
        failed,
        Failed {
            error: Fault(call),
            recovered: false
        }
    );
    assert_eq!(trace.last(), Some(&call));
    // The engine wrote the new leaf before it called the entry behavior.
    assert_eq!(machine.state(), None);
    assert!(machine.is_poisoned());
}

// MARK: Failure at each behavior of a transition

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

// MARK: Machine without a configuration

// sotu[verify error.execution]
#[test]
fn machine_without_a_configuration_rejects_the_event_and_calls_no_function() {
    let call = Call::StateExit(State::Deep);
    let (_, _, mut machine) = failing_transition(call);
    let mut trace = Vec::new();

    let result = machine.handle(OUTER_HANDLES, &mut trace);

    let Err(Failure::Rejected { event, reason }) = result else {
        panic!("expected a rejection, got {result:?}");
    };
    assert_eq!(event, Event::from(OUTER_HANDLES));
    assert_eq!(reason, Rejection::Poisoned);
    assert_eq!(trace, vec![]);
}

#[test]
fn machine_whose_initial_transition_failed_rejects_the_event() {
    let call = Call::StateEntry(State::Deep);
    let mut trace = Vec::new();
    let result = Uninitialized::new(Rig::<ToOuter, Fault>::failing_on(call)).try_init(&mut trace);
    let Err(mut failure) = result else {
        panic!("the machine was set to fail on {call:?}");
    };
    trace.clear();

    let result = failure.machine.handle(OUTER_HANDLES, &mut trace);

    let Err(Failure::Rejected { event, reason }) = result else {
        panic!("expected a rejection, got {result:?}");
    };
    assert_eq!(event, Event::from(OUTER_HANDLES));
    assert_eq!(reason, Rejection::Poisoned);
    assert_eq!(trace, vec![]);
}

// MARK: Leaving a machine without a configuration

#[test]
fn into_inner_returns_the_data_of_a_poisoned_machine_with_the_changes_made_through_it() {
    let call = Call::StateExit(State::Deep);
    let (_, _, mut machine) = failing_transition(call);
    assert!(machine.is_poisoned());
    assert_eq!(machine.armed(), Some(call));

    machine.disarm();
    let data = machine.into_inner();

    assert_eq!(data.armed(), None);
}
