//! Tests of a step whose future the caller drops before the step is complete.
//!
//! These tests poll the futures of the wrappers by hand and drop them after a
//! chosen number of polls. Each behavior call of a test machine suspends
//! once, so poll number `n` of a step ends in the suspension of the `n`th call
//! of the step. A call is in the trace from the moment it starts. The call that
//! is suspended when the future drops is therefore the last entry of the trace,
//! and the engine calls no behavior after it.

use core::future::Future;
use core::pin::pin;
use core::task::{Context, Poll, Waker};
use std::vec;
use std::vec::Vec;

use sotu::awaitable::{StateMachine, Uninitialized};
use sotu::{Failed, Failure, Never, Rejection, Response, Target};

use super::pending::{block_on, poll_counting, set_suspensions};
use super::{deep_to_beside, started_in_deep};
use crate::machine::chain::{Leaf, Log, Probe, nested};
use crate::machine::{
    Answer, Call, Composite, Destination, Effect, Event, Fault, Node, Rig, RigError, Scenario,
    State, ToDeep, ToShallow, take_records,
};

type Machine = StateMachine<Rig<ToDeep, Never>>;

/// The event that moves `Shallow` to `Aux` in the other composite state. The
/// step has the six calls of `SHALLOW_TO_AUX_CALLS`.
fn shallow_to_aux() -> [(Node, Answer); 1] {
    [(
        Node::State(State::Shallow),
        Answer::Transition(Destination::State(State::Aux), Some(Effect::Taken)),
    )]
}

/// The calls of the step of `shallow_to_aux`, in order: the handler, the two
/// exit behaviors, the effect and the two entry behaviors.
const SHALLOW_TO_AUX_CALLS: [Call; 6] = [
    Call::StateEvent(State::Shallow),
    Call::StateExit(State::Shallow),
    Call::CompositeExit(Composite::Outer),
    Call::Effect(Effect::Taken),
    Call::CompositeEntry(Composite::Side),
    Call::StateEntry(State::Aux),
];

/// The calls of the initial transition of the machine, in order.
const INITIAL_CALLS: [Call; 4] = [
    Call::Effect(Effect::Start),
    Call::CompositeEntry(Composite::Outer),
    Call::CompositeEntry(Composite::Inner),
    Call::StateEntry(State::Deep),
];

/// Returns a machine in `Shallow` with an empty trace. The machine ran no
/// behavior.
fn started_in_shallow() -> (Machine, Vec<Call>) {
    let machine = Uninitialized::new(Rig::new()).resume(State::Shallow);

    (machine, Vec::new())
}

/// Polls `future` `polls` times, asserts that each poll returns `Pending`, and
/// drops the future.
fn drop_after<F: Future>(future: F, polls: usize) {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());

    for _ in 0..polls {
        assert!(matches!(future.as_mut().poll(&mut context), Poll::Pending));
    }
}

/// Asserts that `machine` has no configuration and did not end.
fn assert_poisoned<S: Scenario, E: RigError>(machine: &StateMachine<Rig<S, E>>) {
    assert!(machine.is_poisoned());
    assert_eq!(machine.state(), None);
    assert!(machine.termination().is_none());
}

/// Asserts that the poisoned `machine` returns `event` with
/// `Rejection::Poisoned`, calls no behavior and does not suspend.
fn assert_rejects_event<S: Scenario, E: RigError>(
    machine: &mut StateMachine<Rig<S, E>>,
    event: [(Node, Answer); 1],
) {
    let mut trace = Vec::new();
    let (response, pending) = poll_counting(machine.handle(event, &mut trace));

    let Err(Failure::Rejected {
        event: returned,
        reason,
    }) = response
    else {
        panic!("a poisoned machine rejects the event");
    };

    assert_eq!(returned, Event::from(event));
    assert_eq!(reason, Rejection::Poisoned);
    assert_eq!(pending, 0);
    assert_eq!(trace, vec![]);
    assert_poisoned(machine);
}

// MARK: Dropped `handle`

// sotu[verify lifecycle.poison]
#[test]
fn dropping_handle_at_each_suspension_point_poisons_the_machine() {
    // After `polls` polls, the step has started the first `polls` calls. The
    // first call is the handler, which is a suspension point of the selection.
    for polls in 1..=SHALLOW_TO_AUX_CALLS.len() {
        let (mut machine, mut trace) = started_in_shallow();

        set_suspensions(1);
        drop_after(machine.handle(shallow_to_aux(), &mut trace), polls);

        assert_poisoned(&machine);
        assert_eq!(
            trace,
            SHALLOW_TO_AUX_CALLS[..polls],
            "the step dropped after {polls} polls"
        );
    }
}

// sotu[verify history.record]
#[test]
fn dropping_handle_keeps_the_records_that_the_step_made_before_the_drop() {
    for polls in 1..=SHALLOW_TO_AUX_CALLS.len() {
        let (mut machine, mut trace) = started_in_shallow();

        drop(take_records());
        set_suspensions(1);
        drop_after(machine.handle(shallow_to_aux(), &mut trace), polls);

        // The first poll ends in the handler, before the step exits a state.
        // The record of `Outer` exists from the start of the exit of `Shallow`,
        // so a drop in a later behavior call keeps it.
        let expected = if polls == 1 {
            vec![]
        } else {
            vec![(Composite::Outer, State::Shallow)]
        };

        assert_poisoned(&machine);
        assert_eq!(
            take_records(),
            expected,
            "the step dropped after {polls} polls"
        );
    }
}

#[test]
fn handle_that_is_polled_to_the_end_leaves_the_machine_unpoisoned() {
    let (mut machine, mut trace) = started_in_shallow();

    set_suspensions(1);

    let (response, pending) = poll_counting(machine.handle(shallow_to_aux(), &mut trace));

    // The dropping tests drop the future in one of these suspensions.
    assert_eq!(pending, 6);
    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    assert_eq!(trace, SHALLOW_TO_AUX_CALLS);
    assert!(!machine.is_poisoned());
    assert_eq!(machine.state(), Some(&State::Aux));
}

// sotu[verify lifecycle.poison]
#[test]
fn poisoned_machine_returns_the_event_and_runs_no_behavior_until_reset() {
    let (mut machine, mut trace) = started_in_deep();

    set_suspensions(1);
    drop_after(machine.handle(deep_to_beside(), &mut trace), 2);

    assert_poisoned(&machine);
    assert_eq!(
        trace,
        vec![Call::StateEvent(State::Deep), Call::StateExit(State::Deep)]
    );
    trace.clear();

    let (response, pending) = poll_counting(machine.handle(deep_to_beside(), &mut trace));

    let Err(Failure::Rejected { event, reason }) = response else {
        panic!("a poisoned machine rejects the event: {response:?}");
    };

    assert_eq!(event, Event::from(deep_to_beside()));
    assert_eq!(reason, Rejection::Poisoned);
    assert_eq!(pending, 0);
    assert_eq!(trace, vec![]);
    assert_poisoned(&machine);

    // The reset ends the status, and the machine handles the same event.
    set_suspensions(0);
    poll_counting(machine.reset(&mut trace));

    assert!(!machine.is_poisoned());
    assert_eq!(machine.state(), Some(&State::Deep));
    assert_eq!(trace, INITIAL_CALLS);
    trace.clear();

    let (response, _) = poll_counting(machine.handle(deep_to_beside(), &mut trace));

    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Deep),
            Call::StateExit(State::Deep),
            Call::Effect(Effect::Taken),
            Call::StateEntry(State::Beside),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Beside));
}

#[test]
fn handle_that_is_dropped_before_its_first_poll_changes_nothing() {
    let (mut machine, mut trace) = started_in_deep();

    set_suspensions(1);
    drop(machine.handle(deep_to_beside(), &mut trace));

    assert!(!machine.is_poisoned());
    assert_eq!(machine.state(), Some(&State::Deep));
    assert_eq!(trace, vec![]);

    // The same machine handles the event that the dropped future held.
    let (response, _) = poll_counting(machine.handle(deep_to_beside(), &mut trace));

    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    assert_eq!(machine.state(), Some(&State::Beside));
}

// MARK: Dropped completion function

/// The initial leaf is `Shallow`. The completion function of `Aux` answers
/// `Unhandled`, so the leaf stays active after it.
struct Completing;

impl Scenario for Completing {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::state(State::Shallow)
    }

    fn completion(node: Node) -> Option<Answer> {
        (node == Node::State(State::Aux)).then_some(Answer::Unhandled)
    }
}

/// The calls of the step of `shallow_to_aux` in `Completing`: the calls of
/// `SHALLOW_TO_AUX_CALLS` and the completion function of the entered leaf.
const COMPLETING_CALLS: [Call; 7] = [
    Call::StateEvent(State::Shallow),
    Call::StateExit(State::Shallow),
    Call::CompositeExit(Composite::Outer),
    Call::Effect(Effect::Taken),
    Call::CompositeEntry(Composite::Side),
    Call::StateEntry(State::Aux),
    Call::StateCompletion(State::Aux),
];

// sotu[verify lifecycle.poison]
#[test]
fn dropping_handle_inside_a_completion_function_poisons_the_machine() {
    let mut trace = Vec::new();
    let mut machine = Uninitialized::new(Rig::<Completing, Never>::new()).resume(State::Shallow);

    set_suspensions(1);

    let (response, pending) = poll_counting(machine.handle(shallow_to_aux(), &mut trace));

    // The completion function is the last suspension of the step.
    assert_eq!(pending, COMPLETING_CALLS.len());
    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    assert_eq!(trace, COMPLETING_CALLS);
    assert_eq!(machine.state(), Some(&State::Aux));

    let mut trace = Vec::new();
    let mut machine = Uninitialized::new(Rig::<Completing, Never>::new()).resume(State::Shallow);

    drop_after(
        machine.handle(shallow_to_aux(), &mut trace),
        COMPLETING_CALLS.len(),
    );

    assert_poisoned(&machine);
    assert_eq!(trace, COMPLETING_CALLS);
    assert_rejects_event(&mut machine, shallow_to_aux());

    // A reset ends the status.
    trace.clear();
    poll_counting(machine.reset(&mut trace));

    assert_eq!(machine.state(), Some(&State::Shallow));
    assert!(!machine.is_poisoned());
}

// MARK: Dropped recovery segment

/// The initial leaf is `Shallow`. The recovery function names `Beside` with
/// the effect `Start`.
struct Recovering;

impl Scenario for Recovering {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::state(State::Shallow)
    }

    fn recovery<E: RigError>() -> Option<Target<Rig<Self, E>>> {
        Some(Target::state(State::Beside).with(Effect::Start))
    }
}

/// The calls of the step of `shallow_to_aux` in `Recovering` when the exit of
/// `Shallow` fails: the calls until the failure, the recovery function and the
/// entry of the recovery target.
const RECOVERING_CALLS: [Call; 7] = [
    Call::StateEvent(State::Shallow),
    Call::StateExit(State::Shallow),
    Call::Recovery,
    Call::Effect(Effect::Start),
    Call::CompositeEntry(Composite::Outer),
    Call::CompositeEntry(Composite::Inner),
    Call::StateEntry(State::Beside),
];

/// The position in `RECOVERING_CALLS` of the recovery function, which is the
/// first call of the recovery segment.
const RECOVERY_START: usize = 3;

/// Returns a machine in `Shallow` that fails on the exit of `Shallow`.
fn failing_machine() -> StateMachine<Rig<Recovering, Fault>> {
    Uninitialized::new(Rig::failing_on(Call::StateExit(State::Shallow))).resume(State::Shallow)
}

// sotu[verify lifecycle.poison]
#[test]
fn dropping_handle_inside_the_recovery_segment_poisons_the_machine() {
    let mut trace = Vec::new();
    let mut machine = failing_machine();

    set_suspensions(1);

    let (response, pending) = poll_counting(machine.handle(shallow_to_aux(), &mut trace));

    // The step recovers if nobody drops it, and each call of the segment
    // suspends once.
    let Err(Failure::Execution(failed)) = response else {
        panic!("expected an execution failure: {response:?}");
    };
    assert_eq!(
        failed,
        Failed {
            error: Fault(Call::StateExit(State::Shallow)),
            recovered: true
        }
    );
    assert_eq!(pending, RECOVERING_CALLS.len());
    assert_eq!(trace, RECOVERING_CALLS);
    assert_eq!(machine.state(), Some(&State::Beside));

    for polls in RECOVERY_START..=RECOVERING_CALLS.len() {
        let mut trace = Vec::new();
        let mut machine = failing_machine();

        set_suspensions(1);
        drop_after(machine.handle(shallow_to_aux(), &mut trace), polls);

        assert_poisoned(&machine);
        assert_eq!(
            trace,
            RECOVERING_CALLS[..polls],
            "the step dropped after {polls} polls"
        );
        assert_rejects_event(&mut machine, shallow_to_aux());

        // The machine can fail, so the reset is `try_reset`. The initial
        // transition calls no behavior that fails.
        trace.clear();
        let (result, _) = poll_counting(machine.try_reset(&mut trace));

        assert!(result.is_ok());
        assert_eq!(machine.state(), Some(&State::Shallow));
        assert!(!machine.is_poisoned());
    }
}

// MARK: Dropped `reset`

// sotu[verify lifecycle.poison]
#[test]
fn dropping_reset_at_each_suspension_point_poisons_the_machine_until_a_second_reset() {
    for polls in 1..=INITIAL_CALLS.len() {
        let (mut machine, mut trace) = started_in_deep();

        set_suspensions(1);
        drop_after(machine.reset(&mut trace), polls);

        assert_poisoned(&machine);
        assert_eq!(
            trace,
            INITIAL_CALLS[..polls],
            "the reset dropped after {polls} polls"
        );
        trace.clear();

        let (_, pending) = poll_counting(machine.reset(&mut trace));

        assert_eq!(pending, 4);
        assert!(!machine.is_poisoned());
        assert_eq!(machine.state(), Some(&State::Deep));
        assert_eq!(trace, INITIAL_CALLS);
    }
}

/// The calls of the initial transition of a machine that starts in `Shallow`.
const SHALLOW_INITIAL_CALLS: [Call; 2] = [
    Call::CompositeEntry(Composite::Outer),
    Call::StateEntry(State::Shallow),
];

/// Returns a terminated machine whose initial leaf is `Shallow`, with an empty
/// trace.
fn terminated() -> (StateMachine<Rig<ToShallow, Never>>, Vec<Call>) {
    let mut trace = Vec::new();
    let mut machine = block_on(
        0,
        Uninitialized::new(Rig::<ToShallow, Never>::new()).init(&mut trace),
    );
    let event = [(
        Node::State(State::Shallow),
        Answer::Transition(Destination::Terminate, None),
    )];

    let response = block_on(0, machine.handle(event, &mut trace));

    assert!(matches!(response, Ok(Response::Terminated)), "{response:?}");
    assert!(machine.termination().is_some());
    trace.clear();

    (machine, trace)
}

// sotu[verify lifecycle.poison]
#[test]
fn dropping_reset_of_a_terminated_machine_poisons_it_until_a_second_reset() {
    for polls in 1..=SHALLOW_INITIAL_CALLS.len() {
        let (mut machine, mut trace) = terminated();

        set_suspensions(1);
        drop_after(machine.reset(&mut trace), polls);

        // The termination ended with the start of the reset, and nothing
        // replaced it.
        assert_poisoned(&machine);
        assert_eq!(
            trace,
            SHALLOW_INITIAL_CALLS[..polls],
            "the reset dropped after {polls} polls"
        );
        assert_rejects_event(&mut machine, shallow_to_aux());
        trace.clear();

        let (_, pending) = poll_counting(machine.reset(&mut trace));

        assert_eq!(pending, SHALLOW_INITIAL_CALLS.len());
        assert!(!machine.is_poisoned());
        assert!(machine.termination().is_none());
        assert_eq!(machine.state(), Some(&State::Shallow));
        assert_eq!(trace, SHALLOW_INITIAL_CALLS);
    }
}

// sotu[verify lifecycle.poison]
#[test]
fn dropping_reset_of_a_poisoned_machine_leaves_it_poisoned_until_a_second_reset() {
    for polls in 1..=INITIAL_CALLS.len() {
        let (mut machine, mut trace) = started_in_deep();

        set_suspensions(1);
        drop_after(machine.handle(deep_to_beside(), &mut trace), 1);
        assert_poisoned(&machine);
        trace.clear();

        drop_after(machine.reset(&mut trace), polls);

        assert_poisoned(&machine);
        assert_eq!(
            trace,
            INITIAL_CALLS[..polls],
            "the reset dropped after {polls} polls"
        );
        assert_rejects_event(&mut machine, deep_to_beside());
        trace.clear();

        let (_, pending) = poll_counting(machine.reset(&mut trace));

        assert_eq!(pending, INITIAL_CALLS.len());
        assert!(!machine.is_poisoned());
        assert_eq!(machine.state(), Some(&State::Deep));
        assert_eq!(trace, INITIAL_CALLS);
    }
}

// MARK: Steps that end

#[test]
fn step_that_ends_the_machine_leaves_it_terminated_and_not_poisoned() {
    for destination in [
        Destination::Terminate,
        Destination::Exit,
        Destination::State(State::Done),
    ] {
        let mut trace = Vec::new();
        let mut machine = block_on(
            0,
            Uninitialized::new(Rig::<ToShallow, Never>::new()).init(&mut trace),
        );
        let event = [(
            Node::State(State::Shallow),
            Answer::Transition(destination, None),
        )];

        set_suspensions(1);

        let (response, _) = poll_counting(machine.handle(event, &mut trace));

        assert!(
            matches!(response, Ok(Response::Terminated)),
            "{destination:?}: {response:?}"
        );
        assert!(!machine.is_poisoned(), "{destination:?}");
        assert!(machine.termination().is_some(), "{destination:?}");
        assert_eq!(machine.state(), None);
    }
}

// MARK: Dropped step of a chain of submachines

#[test]
fn a_dropped_step_drops_the_chain_of_a_field_innermost_first_and_the_leaf_last() {
    let log = Log::default();
    let level = nested(&log, &["middle", "bottom"]);
    let mut machine = Uninitialized::new(level).resume(Leaf::Busy(Probe::new("root", &log)));

    // The handler of the leaf is the first call of the step, and it suspends.
    set_suspensions(1);
    drop_after(machine.handle((), &mut ()), 1);

    assert_eq!(*log.borrow(), ["bottom", "middle", "root"]);
    assert!(machine.is_poisoned());
    assert_eq!(machine.active_below(), 0);
}
