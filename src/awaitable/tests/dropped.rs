//! Tests of a step whose future the caller drops before the step is complete.
//!
//! These tests poll the futures of the wrappers by hand and drop them after a
//! chosen number of polls. Each behavior call of the test machine suspends
//! once, so poll number `n` of a step ends in the suspension of the `n`th call
//! of the step. A call is in the trace from the moment it starts. The call that
//! is suspended when the future drops is therefore the last entry of the trace,
//! and the engine calls no behavior after it.

use core::future::Future;
use core::pin::pin;
use core::task::{Context, Poll, Waker};
use std::vec;
use std::vec::Vec;

use super::pending::{block_on, poll_counting, set_suspensions};
use super::rig::{Answer, Call, Composite, Destination, Effect, Event, Node, Rig, State, ToDeep};
use crate::awaitable::{StateMachine, Uninitialized};
use crate::{Failure, Never, Rejection, Response};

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

/// The event that moves `Deep` to `Beside` with an effect.
fn deep_to_beside() -> [(Node, Answer); 1] {
    [(
        Node::State(State::Deep),
        Answer::Transition(Destination::State(State::Beside), Some(Effect::Taken)),
    )]
}

/// The calls of the initial transition of the machine, in order.
const INITIAL_CALLS: [Call; 4] = [
    Call::Effect(Effect::Start),
    Call::CompositeEntry(Composite::Outer),
    Call::CompositeEntry(Composite::Inner),
    Call::StateEntry(State::Deep),
];

/// Returns a machine in `Deep` that never suspended, with an empty trace.
fn started() -> (Machine, Vec<Call>) {
    let mut trace = Vec::new();
    let machine = block_on(0, Uninitialized::new(Rig::new()).init(&mut trace));

    trace.clear();

    (machine, trace)
}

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
fn assert_poisoned(machine: &Machine) {
    assert!(machine.is_poisoned());
    assert_eq!(machine.state(), None);
    assert!(machine.termination().is_none());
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
    let (mut machine, mut trace) = started();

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
    let (mut machine, mut trace) = started();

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
