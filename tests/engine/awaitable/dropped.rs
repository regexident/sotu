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

use sotu::Never;
use sotu::awaitable::{StateMachine, Uninitialized};

use super::pending::set_suspensions;
use crate::machine::chain::{Leaf, Log, Probe, nested};
use crate::machine::{
    Answer, Call, Composite, Destination, Effect, Node, Rig, RigError, Scenario, State, ToDeep,
    take_records,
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
