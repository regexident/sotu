use std::sync::Mutex;
use std::vec;
use std::vec::Vec;

use crate::blocking::{InitFailure, StateMachine, Uninitialized};
use crate::{Never, Termination};

mod choice;
mod choice_chains;
mod choice_failures;
mod choice_sources;
mod choice_targets;
mod completion;
mod data;
mod deferral;
mod failures;
mod ill_formed;
mod infallible;
mod lifecycle;
mod local;
mod recovery;
mod rig;
mod selection;
mod termination;
mod transitions;
mod unsupported;

use rig::{
    Call, Choice, Composite, Effect, Fault, Rig, Scenario, State, ToChoice, ToDeep, ToDocked,
    ToDone, ToHistory, ToIdle, ToOuter,
};

/// Initializes a machine that cannot fail and returns it with its trace.
fn init<S: Scenario>() -> (StateMachine<Rig<S, Never>>, Vec<Call>) {
    let mut trace = Vec::new();
    let machine = Uninitialized::new(Rig::new()).init(&mut trace);

    (machine, trace)
}

/// Initializes a machine that cannot fail and returns it with an empty trace,
/// so that the trace of a test starts with its first event.
fn started<S: Scenario>() -> (StateMachine<Rig<S, Never>>, Vec<Call>) {
    let (machine, mut trace) = init::<S>();

    trace.clear();

    (machine, trace)
}

// MARK: Initial compound transition

// sotu[verify lifecycle.init]
// uml[verify sm.evt.initialization-wait-point]
// uml[verify sm.trans.initial-transition-root]
// uml[verify sm.core.region-activation-time]
// uml[verify sm.core.region-default-activation]
// uml[verify sm.pseudo.initial-pseudostate-start]
// uml[verify sm.entry.composite-default-entry]
#[test]
fn init_with_composite_target_runs_each_initial_effect_after_the_entry_of_its_composite() {
    let (machine, trace) = init::<ToOuter>();

    assert_eq!(
        trace,
        vec![
            Call::Effect(Effect::Start),
            Call::CompositeEntry(Composite::Outer),
            Call::Effect(Effect::OuterInitial),
            Call::CompositeEntry(Composite::Inner),
            Call::Effect(Effect::InnerInitial),
            Call::StateEntry(State::Deep),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Deep));
    assert!(!machine.is_poisoned());
}

// uml[verify sm.core.region-explicit-activation]
// uml[verify sm.entry.composite-explicit-entry]
// uml[verify sm.entry.entry-after-effect]
// uml[verify sm.trans.effect-before-composite-entry]
#[test]
fn init_with_nested_leaf_target_enters_its_composites_without_initial_effects() {
    let (machine, trace) = init::<ToDeep>();

    assert_eq!(
        trace,
        vec![
            Call::Effect(Effect::Start),
            Call::CompositeEntry(Composite::Outer),
            Call::CompositeEntry(Composite::Inner),
            Call::StateEntry(State::Deep),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Deep));
}

#[test]
fn init_without_an_effect_calls_no_effect_function() {
    let (machine, trace) = init::<ToIdle>();

    assert_eq!(trace, vec![Call::StateEntry(State::Idle)]);
    assert_eq!(machine.state(), Some(&State::Idle));
}

#[test]
fn init_with_a_choice_target_runs_the_effect_then_the_choice_then_the_returned_segment() {
    let (machine, trace) = init::<ToChoice>();

    // The choice function returns `Idle` only if it sees the initial effect.
    assert_eq!(
        trace,
        vec![
            Call::Effect(Effect::Start),
            Call::Choice(Choice::Pick),
            Call::Effect(Effect::Chosen),
            Call::StateEntry(State::Idle),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Idle));
    assert!(!machine.is_poisoned());
}

// uml[verify sm.trans.termination-on-completion]
// uml[verify sm.meta.final-state-no-entry-behavior]
#[test]
fn init_with_top_level_final_state_target_terminates_the_machine_without_entry_behavior() {
    let (machine, trace) = init::<ToDone>();

    assert_eq!(trace, vec![Call::Effect(Effect::Start)]);
    assert!(
        matches!(machine.termination(), Some(Termination::Completed)),
        "{:?}",
        machine.termination()
    );
    assert_eq!(machine.state(), None);
    assert!(!machine.is_poisoned());
}

// MARK: Uninitialized

static LAMP: Mutex<Option<Uninitialized<Rig<ToOuter, Never>>>> =
    Mutex::new(Some(Uninitialized::new(Rig::new())));

// sotu[verify lifecycle.init]
#[test]
fn machine_in_a_static_can_be_taken_and_initialized() {
    let uninitialized = LAMP.lock().ok().and_then(|mut slot| slot.take());
    let mut trace = Vec::new();

    let machine = uninitialized.map(|uninitialized| uninitialized.init(&mut trace));

    assert_eq!(
        machine.as_ref().and_then(|machine| machine.state()),
        Some(&State::Deep)
    );
    assert_eq!(trace.len(), 6);
}

#[test]
fn state_machine_dereferences_to_the_data_it_was_built_with() {
    let mut trace = Vec::new();
    let armed = Rig::<ToIdle, Never>::failing_on(Call::StateEntry(State::Deep));
    let mut machine = Uninitialized::new(armed).init(&mut trace);

    assert_eq!(machine.armed(), Some(Call::StateEntry(State::Deep)));

    machine.disarm();

    assert_eq!(machine.armed(), None);
}

// MARK: Failures

/// Runs `try_init` on a machine that fails on `call` and returns the failure
/// with the trace.
fn failing_init(call: Call) -> (InitFailure<Rig<ToOuter, Fault>>, Vec<Call>) {
    let mut trace = Vec::new();
    let result = Uninitialized::new(Rig::failing_on(call)).try_init(&mut trace);

    let Err(failure) = result else {
        panic!("the machine was set to fail on {call:?}");
    };

    (failure, trace)
}

// sotu[verify error.execution]
#[test]
fn failing_effect_stops_init_before_any_entry_behavior() {
    let call = Call::Effect(Effect::Start);
    let (failure, trace) = failing_init(call);

    assert_eq!(trace, vec![call]);
    assert_eq!(failure.error, Fault(call));
    assert!(!failure.recovered);
    assert_eq!(failure.machine.state(), None);
    assert!(failure.machine.is_poisoned());
}

#[test]
fn failing_composite_entry_stops_init_before_its_initial_effect() {
    let call = Call::CompositeEntry(Composite::Outer);
    let (failure, trace) = failing_init(call);

    assert_eq!(trace, vec![Call::Effect(Effect::Start), call]);
    assert_eq!(failure.error, Fault(call));
    assert!(failure.machine.is_poisoned());
}

#[test]
fn failing_leaf_entry_leaves_the_machine_without_a_configuration() {
    let call = Call::StateEntry(State::Deep);
    let (failure, trace) = failing_init(call);

    assert_eq!(trace.last(), Some(&call));
    assert_eq!(trace.len(), 6);
    assert_eq!(failure.error, Fault(call));
    assert!(!failure.recovered);
    // The engine wrote the leaf before it called the entry behavior.
    assert_eq!(failure.machine.state(), None);
    assert!(failure.machine.is_poisoned());
}

// sotu[verify error.execution]
#[test]
fn failing_entry_of_the_initial_leaf_returns_the_error_and_a_poisoned_machine() {
    let call = Call::StateEntry(State::Deep);
    let (failure, trace) = failing_init(call);

    assert_eq!(
        trace,
        vec![
            Call::Effect(Effect::Start),
            Call::CompositeEntry(Composite::Outer),
            Call::Effect(Effect::OuterInitial),
            Call::CompositeEntry(Composite::Inner),
            Call::Effect(Effect::InnerInitial),
            call,
        ]
    );
    assert_eq!(failure.error, Fault(call));
    assert!(!failure.recovered);
    assert_eq!(failure.machine.state(), None);
    assert!(failure.machine.is_poisoned());
}

// MARK: Vertices that the engine cannot enter

/// Defines the debug and the release test of a scenario whose initial target
/// the engine cannot enter.
macro_rules! unsupported_vertex {
    ($name:ident, $scenario:ty, $release_trace:expr, $release_state:expr) => {
        mod $name {
            use super::*;

            #[cfg(debug_assertions)]
            #[test]
            #[should_panic(expected = "cannot enter")]
            fn init_asserts_in_a_debug_build() {
                init::<$scenario>();
            }

            #[cfg(not(debug_assertions))]
            #[test]
            fn init_ends_the_transition_in_a_release_build() {
                let expected: Option<&State> = $release_state;
                let (machine, trace) = init::<$scenario>();

                assert_eq!(trace, $release_trace);
                assert_eq!(machine.state(), expected);
                assert_eq!(machine.is_poisoned(), expected.is_none());
            }
        }
    };
}

unsupported_vertex!(
    history_target,
    ToHistory,
    vec![
        Call::Effect(Effect::Start),
        Call::CompositeEntry(Composite::Outer),
        Call::Effect(Effect::OuterInitial),
        Call::CompositeEntry(Composite::Inner),
        Call::Effect(Effect::InnerInitial),
        Call::StateEntry(State::Deep),
    ],
    Some(&State::Deep)
);
unsupported_vertex!(
    submachine_state_target,
    ToDocked,
    vec![Call::Effect(Effect::Start)],
    None
);
