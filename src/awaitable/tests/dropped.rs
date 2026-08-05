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
use std::vec::Vec;

use super::pending::{poll_counting, set_suspensions};
use super::rig::{Answer, Call, Composite, Destination, Effect, Node, Rig, State, ToDeep};
use crate::awaitable::{StateMachine, Uninitialized};
use crate::{Never, Response};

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

    // The dropping test drops the future in one of these suspensions.
    assert_eq!(pending, 6);
    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    assert_eq!(trace, SHALLOW_TO_AUX_CALLS);
    assert!(!machine.is_poisoned());
    assert_eq!(machine.state(), Some(&State::Aux));
}
