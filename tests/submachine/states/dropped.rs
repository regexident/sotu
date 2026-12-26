//! Tests of a step of a generated awaitable parent whose future the caller drops
//! while a behavior of an awaitable child is suspended.
//!
//! Each function of the bay and of the pump suspends once. A function that has a
//! name in the trace writes it before it suspends, so poll number `n` of a step
//! ends in the suspension of the `n`th behavior of the step, and the trace holds
//! the entries of the first `n` behaviors when the future drops. The engine
//! calls no behavior after that. The completion function of `Leaf` and of `Side`
//! writes no entry, so the last poll of a step that enters one of these states
//! has no entry of its own.

use core::future::Future;
use core::pin::pin;
use core::task::{Context, Poll, Waker};

use sotu::{Failure, Rejection};

use super::rig::{StateMachine, init, reset, run, send};
use super::states::bay::{Bay, Command, Input, State};
use super::states::pump::{self, Step};
use crate::Trace;
use crate::pending::poll_counting;

/// The trace entries of the step of `EnterA` in `DockB`, in order. The pump of
/// `DockB` exits, and the pump of `DockA` enters.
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

/// The number of behaviors of the step of `EnterA` in `DockB`. The last one is
/// the completion function of `Leaf` in the pump of `DockA`.
const DOCK_B_TO_A_BEHAVIORS: usize = 11;

/// The trace entries of the step of `Step` in `DockA`. The pump selects, and the
/// transition of the pump runs.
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

/// Returns a machine in `DockA` with `Leaf` active in its pump.
fn in_dock_a() -> StateMachine<Bay> {
    let (mut machine, _) = init(Bay::default());

    run(&mut machine, Input::Command(Command::EnterA));

    machine
}

/// Returns a machine in `DockB` with `Leaf` active in its pump. The pump of
/// `DockA` did not run.
fn in_dock_b() -> StateMachine<Bay> {
    let (mut machine, _) = init(Bay::default());

    run(&mut machine, Input::Command(Command::EnterB));

    machine
}

/// Polls the future of `machine.handle(event, trace)` `polls` times, asserts
/// that each poll returns `Pending`, and drops the future.
fn drop_after(machine: &mut StateMachine<Bay>, event: Input, trace: &mut Trace, polls: usize) {
    let mut future = pin!(machine.handle(event, trace));
    let mut context = Context::from_waker(Waker::noop());

    for _ in 0..polls {
        assert!(matches!(future.as_mut().poll(&mut context), Poll::Pending));
    }
}

/// Asserts that `machine` has no configuration and did not end.
fn assert_poisoned(machine: &StateMachine<Bay>) {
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
    // The behaviors 2 and 3 are the exit behaviors of the pump of `DockB`, and
    // the behaviors 8 to 11 are the effect of the initial transition, the entry
    // behaviors and the completion function of the pump of `DockA`.
    for polls in 1..=DOCK_B_TO_A_BEHAVIORS {
        let mut machine = in_dock_b();
        let mut trace = Trace::new();

        drop_after(
            &mut machine,
            Input::Command(Command::EnterA),
            &mut trace,
            polls,
        );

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
    // The first call is the handler of the leaf of the pump, which selects
    // before the bay. The other calls belong to the transition of the pump.
    for polls in 1..=CHILD_STEP_BEHAVIORS {
        let mut machine = in_dock_a();
        let mut trace = Trace::new();

        drop_after(&mut machine, Input::Step(Step), &mut trace, polls);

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
    let mut trace = Trace::new();

    // Poll 2 ends in the suspended exit behavior of the pump of `DockB`.
    drop_after(&mut machine, Input::Command(Command::EnterA), &mut trace, 2);

    assert_poisoned(&machine);
    assert_eq!(trace, ["b.event", "leaf.exit"]);

    let (result, rejected_trace) = send(&mut machine, Input::Command(Command::EnterA));

    assert!(
        matches!(
            result,
            Err(Failure::Rejected {
                event: Input::Command(Command::EnterA),
                reason: Rejection::Poisoned,
            })
        ),
        "{result:?}"
    );
    assert_eq!(rejected_trace, Trace::new());
    assert_poisoned(&machine);

    // The reset runs the initial transition of the bay and empties its history.
    // The machine then handles the event that it rejected.
    let reset_trace = reset(&mut machine);

    assert!(!machine.is_poisoned());
    assert_eq!(machine.state(), Some(&State::Idle));
    assert_eq!(reset_trace, ["idle.entry"]);

    let step = run(&mut machine, Input::Command(Command::EnterA));

    assert_eq!(
        step,
        [
            "idle.event",
            "idle.exit",
            "entry_a",
            "group.entry",
            "a.entry",
            "child.initial",
            "region.entry",
            "leaf.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::DockA));
    assert_eq!(machine.dock_a.state(), Some(&pump::State::Leaf));
}

#[test]
fn a_step_that_is_polled_to_the_end_leaves_the_machine_unpoisoned() {
    let mut machine = in_dock_b();
    let mut trace = Trace::new();

    let (result, pending) =
        poll_counting(machine.handle(Input::Command(Command::EnterA), &mut trace));

    // One suspension for each behavior. The tests above drop in each of them.
    assert_eq!(pending, DOCK_B_TO_A_BEHAVIORS);
    assert!(result.is_ok(), "{result:?}");
    assert_eq!(trace, DOCK_B_TO_A);
    assert!(!machine.is_poisoned());
    assert_eq!(machine.state(), Some(&State::DockA));
    assert_eq!(machine.dock_a.state(), Some(&pump::State::Leaf));
}
