//! Tests of what a submachine state keeps between its activations, and of the
//! event maps that a parent names.

use sotu::Response;

use super::child::{self, Input as ChildInput, Who};
use super::parent::{Input, Parent, State};
use super::{StateMachine, init, reset, run, send};

fn started() -> StateMachine<Parent> {
    init(Parent::default()).0
}

// MARK: Event maps

// sotu[verify submachine.events]
#[test]
fn a_parent_names_the_event_map_of_each_submachine_state() {
    let mut machine = started();

    run(&mut machine, Input::ToB);
    let (b_result, b_trace) = send(&mut machine, Input::B(ChildInput::Winner(Who::Dock)));
    let (a_result, a_trace) = send(&mut machine, Input::A(ChildInput::Winner(Who::Leaf)));

    assert!(matches!(b_result, Ok(Response::Consumed)), "{b_result:?}");
    assert_eq!(b_trace, ["leaf.event", "region.event", "b.event"]);
    // `DockA` is not active, and its map projects `A`. `DockB` does not.
    assert!(matches!(a_result, Ok(Response::Discarded)), "{a_result:?}");
    assert_eq!(a_trace, ["b.event"]);
}

// MARK: Distinct instantiation

// uml[verify sm.sub.distinct-instantiation]
// sotu[verify submachine.field+2]
#[test]
fn two_submachine_states_of_one_child_type_keep_their_own_data_and_history() {
    let mut machine = started();

    run(&mut machine, Input::ToA);
    run(&mut machine, Input::A(ChildInput::Step));
    let to_b = run(&mut machine, Input::ToB);

    // The history of `DockA` holds `Side`, and `DockB` starts by default.
    assert_eq!(
        to_b,
        [
            "a.event",
            "side.exit",
            "region.exit",
            "a.exit",
            "group.exit",
            "to_b",
            "b.entry",
            "child.initial",
            "region.entry",
            "leaf.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::DockB));
    assert_eq!(machine.dock_b.state(), Some(&child::State::Leaf));
    assert_eq!((machine.dock_a.entered, machine.dock_b.entered), (1, 1));

    let to_a = run(&mut machine, Input::ToA);

    // `DockA` resumes in `Side` and does not enter `Leaf`. The history of
    // `DockB` now holds `Leaf`.
    assert_eq!(
        to_a,
        [
            "b.event",
            "leaf.exit",
            "region.exit",
            "b.exit",
            "to_a",
            "group.entry",
            "a.entry",
            "child.initial",
            "region.entry",
            "side.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::DockA));
    assert_eq!(machine.dock_a.state(), Some(&child::State::Side));
    assert_eq!((machine.dock_a.entered, machine.dock_b.entered), (1, 1));

    run(&mut machine, Input::ToB);

    assert_eq!(machine.state(), Some(&State::DockB));
    assert_eq!(machine.dock_b.state(), Some(&child::State::Leaf));
    assert_eq!((machine.dock_a.entered, machine.dock_b.entered), (1, 2));
}

// MARK: State of a child

// sotu[verify submachine.encapsulation]
#[test]
fn the_field_of_a_submachine_state_reports_the_leaf_of_its_child_only_while_the_state_is_active() {
    let mut machine = started();

    // Before the first entry, the field has no configuration.
    assert_eq!(machine.state(), Some(&State::Idle));
    assert_eq!(machine.dock_a.state(), None);

    run(&mut machine, Input::ToA);

    assert_eq!(machine.state(), Some(&State::DockA));
    assert_eq!(machine.dock_a.state(), Some(&child::State::Leaf));

    // A transition inside the child changes the leaf in the field and leaves
    // the leaf of the parent as it is.
    run(&mut machine, Input::A(ChildInput::Step));

    assert_eq!(machine.state(), Some(&State::DockA));
    assert_eq!(machine.dock_a.state(), Some(&child::State::Side));

    // A transition of the parent out of the submachine state removes the
    // configuration of the child and keeps the field of the other state.
    run(&mut machine, Input::Leave);

    assert_eq!(machine.state(), Some(&State::Idle));
    assert_eq!(machine.dock_a.state(), None);
    assert_eq!(machine.dock_b.state(), None);
}

// MARK: Entry through an entry value

#[test]
fn an_entry_target_enters_the_composite_states_and_the_child_at_its_initial_leaf() {
    let mut machine = started();

    let (result, trace) = send(&mut machine, Input::EntryA);

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    assert_eq!(
        trace,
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
    assert_eq!(machine.dock_a.state(), Some(&child::State::Leaf));
    assert_eq!((machine.dock_a.entered, machine.dock_b.entered), (1, 0));
}

#[test]
fn an_entry_target_of_a_submachine_state_outside_any_composite_state_enters_only_the_child() {
    let mut machine = started();

    let (result, trace) = send(&mut machine, Input::EntryB);

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    assert_eq!(
        trace,
        [
            "idle.event",
            "idle.exit",
            "entry_b",
            "b.entry",
            "child.initial",
            "region.entry",
            "leaf.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::DockB));
    assert_eq!(machine.dock_b.state(), Some(&child::State::Leaf));
}

#[test]
fn an_entry_target_runs_the_initial_transition_of_the_child_with_its_own_history() {
    let mut machine = started();

    run(&mut machine, Input::ToA);
    run(&mut machine, Input::A(ChildInput::Step));
    run(&mut machine, Input::Leave);
    let trace = run(&mut machine, Input::EntryA);

    // The history of the child holds `Side`, so its initial transition resumes
    // there, as it does for a target that names the state `DockA(None)`.
    assert_eq!(
        trace,
        [
            "idle.event",
            "idle.exit",
            "entry_a",
            "group.entry",
            "a.entry",
            "child.initial",
            "region.entry",
            "side.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::DockA));
    assert_eq!(machine.dock_a.state(), Some(&child::State::Side));
}

// MARK: History of the parent

#[test]
fn a_history_target_without_a_record_enters_the_default_of_the_composite_state() {
    let mut machine = started();

    let trace = run(&mut machine, Input::ToGroupHistory);

    assert_eq!(
        trace,
        [
            "idle.event",
            "idle.exit",
            "to_group",
            "group.entry",
            "held.entry"
        ]
    );
    assert_eq!(machine.state(), Some(&State::Held));
}

#[test]
fn a_history_target_that_restores_a_submachine_state_enters_its_child_by_default() {
    let mut machine = started();

    run(&mut machine, Input::ToA);
    run(&mut machine, Input::A(ChildInput::Step));
    run(&mut machine, Input::Leave);
    let trace = run(&mut machine, Input::ToGroupHistory);

    assert_eq!(
        trace,
        [
            "idle.event",
            "idle.exit",
            "to_group",
            "group.entry",
            "a.entry",
            "child.initial",
            "region.entry",
            "side.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::DockA));
    assert_eq!(machine.dock_a.state(), Some(&child::State::Side));
}

// MARK: Reset

/// The trace of the entry of `DockA` with a transition from `Idle`, for a child
/// that starts at its default.
const TO_A_BY_DEFAULT: [&str; 8] = [
    "idle.event",
    "idle.exit",
    "to_a",
    "group.entry",
    "a.entry",
    "child.initial",
    "region.entry",
    "leaf.entry",
];

// sotu[verify lifecycle.reset]
#[test]
fn a_reset_clears_the_history_of_the_child_of_a_submachine_state_that_is_not_active() {
    let mut machine = started();

    run(&mut machine, Input::ToA);
    run(&mut machine, Input::A(ChildInput::Step));
    // `DockA` exits with the child in `Side`, and the child records it.
    run(&mut machine, Input::ToB);

    let reset_trace = reset(&mut machine);

    assert_eq!(machine.dock_a.state(), None);

    let enter = run(&mut machine, Input::ToA);

    assert_eq!(reset_trace, ["idle.entry"]);
    // Without the reset, the child resumes in `Side` and does not enter `Leaf`.
    assert_eq!(enter, TO_A_BY_DEFAULT);
    assert_eq!(machine.state(), Some(&State::DockA));
    assert_eq!(machine.dock_a.state(), Some(&child::State::Leaf));
    // The reset keeps the data of the child, which counted the first entry.
    assert_eq!(machine.dock_a.entered, 2);
}

// sotu[verify lifecycle.reset]
#[test]
fn a_reset_clears_the_history_of_the_child_of_the_active_submachine_state() {
    let mut machine = started();

    run(&mut machine, Input::ToA);
    run(&mut machine, Input::A(ChildInput::Step));
    // The child leaves `Region` and stays active in `Idle`. `Region` records
    // `Side` for its history.
    let to_idle = run(&mut machine, Input::A(ChildInput::Conflict));

    assert_eq!(
        to_idle,
        [
            "side.event",
            "region.event",
            "side.exit",
            "region.exit",
            "region.conflict",
            "idle.entry",
        ]
    );

    let reset_trace = reset(&mut machine);

    assert_eq!(machine.dock_a.state(), None);

    let enter = run(&mut machine, Input::ToA);

    assert_eq!(reset_trace, ["idle.entry"]);
    assert_eq!(enter, TO_A_BY_DEFAULT);
    assert_eq!(machine.state(), Some(&State::DockA));
    assert_eq!(machine.dock_a.state(), Some(&child::State::Leaf));
}
