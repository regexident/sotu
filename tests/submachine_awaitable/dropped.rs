//! Tests of a step of an awaitable parent whose future the caller drops while a
//! behavior of a child is suspended.
//!
//! Each behavior of the parent and of the child suspends once. A behavior
//! writes its trace entry before it suspends, so poll number `n` of a step ends
//! in the suspension of the `n`th behavior of the step, and the trace holds the
//! entries of the first `n` behaviors when the future drops. The engine calls no
//! behavior after that. The completion function of a state writes no entry if
//! it selects no transition, so the last poll of a step that enters a state
//! has no entry of its own.

use core::future::Future;
use core::pin::pin;
use core::task::{Context, Poll, Waker};

use sotu::{Failure, Rejection};

use super::child::{self, Input as ChildInput};
use super::parent::{Input, Parent, State};
use super::rig::{StateMachine, Trace, init, run};
use crate::pending::{block_on, poll_counting};

/// The trace entries of the step of `ToA` in `DockB`, in order. The child of
/// `DockB` exits, and the child of `DockA` enters.
const DOCK_B_TO_A: [&str; 10] = [
    "b.event",
    "leaf.exit",
    "region.exit",
    "b.exit",
    "to_a",
    "group.entry",
    "a.entry",
    "child.initial",
    "region.entry",
    "leaf.entry",
];

/// The number of behaviors of the step of `ToA` in `DockB`. The last one is the
/// completion function of `Leaf` in the child of `DockA`.
const DOCK_B_TO_A_BEHAVIORS: usize = 11;

/// The trace entries of the step of `Step` in `DockA`. The child selects, and
/// the transition of the child runs.
const CHILD_STEP: [&str; 4] = ["leaf.event", "leaf.exit", "child.step", "side.entry"];

/// The number of behaviors of the step of `Step` in `DockA`. The last one is the
/// completion function of `Side`.
const CHILD_STEP_BEHAVIORS: usize = 5;

/// Returns the trace entries of the first `behaviors` behaviors of a step whose
/// complete trace is `entries`.
fn entries_of_first<const N: usize>(
    entries: &[&'static str; N],
    behaviors: usize,
) -> Vec<&'static str> {
    entries[..behaviors.min(N)].to_vec()
}

/// Returns a machine in `DockB` with `Leaf` active in its child.
fn in_dock_b() -> StateMachine<Parent> {
    let mut machine = init(Parent::default()).0;

    run(&mut machine, Input::ToB);

    machine
}

/// Returns a machine in `DockA` with `Leaf` active in its child.
fn in_dock_a() -> StateMachine<Parent> {
    let mut machine = init(Parent::default()).0;

    run(&mut machine, Input::ToA);

    machine
}

/// Polls the future of `machine.handle(event, trace)` `polls` times, asserts
/// that each poll returns `Pending`, and drops the future.
fn drop_after(machine: &mut StateMachine<Parent>, event: Input, trace: &mut Trace, polls: usize) {
    let mut future = pin!(machine.handle(event, trace));
    let mut context = Context::from_waker(Waker::noop());

    for _ in 0..polls {
        assert!(matches!(future.as_mut().poll(&mut context), Poll::Pending));
    }
}

/// Asserts that `machine` has no configuration and did not end.
fn assert_poisoned(machine: &StateMachine<Parent>) {
    assert!(machine.is_poisoned());
    assert_eq!(machine.state(), None);
    assert!(machine.termination().is_none());
    // The configuration of a child drops with the future, so the fields of the
    // submachine states hold none.
    assert_eq!(machine.dock_a.state(), None);
    assert_eq!(machine.dock_b.state(), None);
}

// sotu[verify lifecycle.poison]
#[test]
fn dropping_a_step_at_each_behavior_of_a_child_poisons_the_machine() {
    // The behaviors 2 and 3 are the exit behaviors of the child of `DockB`, and
    // the behaviors 8 to 11 are the entry behaviors and the completion function
    // of the child of `DockA`.
    for polls in 1..=DOCK_B_TO_A_BEHAVIORS {
        let mut machine = in_dock_b();
        let mut trace = Vec::new();

        drop_after(&mut machine, Input::ToA, &mut trace, polls);

        assert_poisoned(&machine);
        assert_eq!(
            trace,
            entries_of_first(&DOCK_B_TO_A, polls),
            "the step dropped after {polls} polls"
        );
    }
}

// sotu[verify lifecycle.poison]
#[test]
fn dropping_a_step_in_the_selection_or_the_transition_of_a_child_poisons_the_machine() {
    // The first call is the handler of the leaf of the child, which selects
    // before the parent. The other calls belong to the transition of the child.
    for polls in 1..=CHILD_STEP_BEHAVIORS {
        let mut machine = in_dock_a();
        let mut trace = Vec::new();

        drop_after(&mut machine, Input::A(ChildInput::Step), &mut trace, polls);

        assert_poisoned(&machine);
        assert_eq!(
            trace,
            entries_of_first(&CHILD_STEP, polls),
            "the step dropped after {polls} polls"
        );
    }
}

#[test]
fn a_poisoned_machine_rejects_the_next_event_and_a_reset_makes_it_work_again() {
    let mut machine = in_dock_b();
    let mut trace = Vec::new();

    // Poll 2 ends in the suspended exit behavior of the child of `DockB`.
    drop_after(&mut machine, Input::ToA, &mut trace, 2);

    assert_poisoned(&machine);
    assert_eq!(trace, ["b.event", "leaf.exit"]);

    let mut rejected_trace = Vec::new();
    let result = block_on(machine.handle(Input::ToA, &mut rejected_trace));

    assert!(
        matches!(
            result,
            Err(Failure::Rejected {
                event: Input::ToA,
                reason: Rejection::Poisoned,
            })
        ),
        "{result:?}"
    );
    assert_eq!(rejected_trace, Vec::<&str>::new());
    assert_poisoned(&machine);

    // The reset runs the initial transition of the parent and empties its
    // history. The machine then handles the event that it rejected.
    let mut reset_trace = Vec::new();

    if let Err(failed) = block_on(machine.try_reset(&mut reset_trace)) {
        panic!("the reset failed with {:?}", failed.error);
    }

    assert!(!machine.is_poisoned());
    assert_eq!(machine.state(), Some(&State::Idle));
    assert_eq!(reset_trace, ["idle.entry"]);

    let step = run(&mut machine, Input::ToA);

    assert_eq!(
        step,
        [
            "idle.event",
            "idle.exit",
            "to_a",
            "group.entry",
            "a.entry",
            "child.initial",
            "region.entry",
            "leaf.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::DockA));
    assert_eq!(machine.dock_a.state(), Some(&child::State::Leaf));
}

#[test]
fn a_step_that_is_polled_to_the_end_leaves_the_machine_unpoisoned() {
    let mut machine = in_dock_b();
    let mut trace = Vec::new();

    let (result, pending) = poll_counting(machine.handle(Input::ToA, &mut trace));

    // One suspension for each behavior. The tests above drop in each of them.
    assert_eq!(pending, DOCK_B_TO_A_BEHAVIORS);
    assert!(result.is_ok(), "{result:?}");
    assert_eq!(trace, DOCK_B_TO_A);
    assert!(!machine.is_poisoned());
    assert_eq!(machine.state(), Some(&State::DockA));
    assert_eq!(machine.dock_a.state(), Some(&child::State::Leaf));
}
