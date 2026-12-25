//! Tests of what a generated parent keeps for its children between the
//! activations of its submachine states: the history of a child, which the field
//! of the child holds, and the data of a child. A reset clears the history.
//!
//! The scenarios run in each combination of modes, with the same steps and the
//! same expected traces.

use sotu::Response;

use super::bay::{Bay, Command, Input, State};
use super::pump::{self, Conflict, Step};
use super::rig::{StateMachine, init, reset, run, send};

/// Returns a bay that left `DockA` while the pump was in `Side`.
fn left_with_the_pump_in_side() -> StateMachine<Bay> {
    let (mut machine, _) = init(Bay::default());

    run(&mut machine, Input::Command(Command::EnterA));
    run(&mut machine, Input::Step(Step));

    assert_eq!(machine.state(), Some(&State::DockA));
    assert_eq!(machine.dock_a.state(), Some(&pump::State::Side));

    run(&mut machine, Input::Command(Command::Leave));

    assert_eq!(machine.state(), Some(&State::Idle));

    machine
}

#[test]
fn the_target_of_a_submachine_state_resumes_the_child_where_its_own_history_says() {
    let mut machine = left_with_the_pump_in_side();

    let (result, trace) = send(&mut machine, Input::Command(Command::EnterA));

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    // The target names no configuration of the child. The initial transition
    // of the child takes the history that the parent keeps for it, so that the
    // child resumes in `Side` and does not enter `Leaf`.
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
    assert_eq!(machine.dock_a.state(), Some(&pump::State::Side));
}

#[test]
fn a_history_target_of_the_parent_that_restores_a_submachine_state_enters_its_child_by_default() {
    let mut machine = left_with_the_pump_in_side();

    let (result, trace) = send(&mut machine, Input::Command(Command::ToGroupHistory));

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    // The history of `Group` holds `DockA`. The machine does not restore the
    // leaf of the child directly. It runs the initial transition of the child,
    // and that transition resumes in `Side` from the history of the child.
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
    assert_eq!(machine.dock_a.state(), Some(&pump::State::Side));
}

// uml[verify sm.sub.distinct-instantiation]
// sotu[verify submachine.field+2]
#[test]
fn two_submachine_states_of_one_child_type_keep_their_own_data_and_history() {
    let (mut machine, _) = init(Bay::default());

    run(&mut machine, Input::Command(Command::EnterA));
    run(&mut machine, Input::Step(Step));
    let to_b = run(&mut machine, Input::Command(Command::EnterB));

    // The history of `DockA` holds `Side`. `DockB` has no history, so that its
    // pump starts in `Leaf`.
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
    assert_eq!(machine.dock_b.state(), Some(&pump::State::Leaf));
    assert_eq!((machine.dock_a.entered, machine.dock_b.entered), (1, 1));

    let to_a = run(&mut machine, Input::Command(Command::EnterA));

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
    assert_eq!(machine.dock_a.state(), Some(&pump::State::Side));
    assert_eq!((machine.dock_a.entered, machine.dock_b.entered), (1, 1));

    run(&mut machine, Input::Command(Command::EnterB));

    // `DockB` resumes in `Leaf` and counts its second entry. `DockA` stays at
    // one.
    assert_eq!(machine.state(), Some(&State::DockB));
    assert_eq!(machine.dock_b.state(), Some(&pump::State::Leaf));
    assert_eq!((machine.dock_a.entered, machine.dock_b.entered), (1, 2));
}

// MARK: The field of a submachine state

// sotu[verify submachine.encapsulation]
#[test]
fn the_field_of_a_submachine_state_reports_the_leaf_of_its_child_only_while_the_state_is_active() {
    let (mut machine, _) = init(Bay::default());

    // Before the first entry, the field has no configuration.
    assert_eq!(machine.state(), Some(&State::Idle));
    assert_eq!(machine.dock_a.state(), None);

    run(&mut machine, Input::Command(Command::EnterA));

    assert_eq!(machine.state(), Some(&State::DockA));
    assert_eq!(machine.dock_a.state(), Some(&pump::State::Leaf));

    // A transition inside the child changes the leaf in the field and leaves
    // the leaf of the parent as it is.
    run(&mut machine, Input::Step(Step));

    assert_eq!(machine.state(), Some(&State::DockA));
    assert_eq!(machine.dock_a.state(), Some(&pump::State::Side));

    // A transition of the parent out of the submachine state removes the
    // configuration of the child and keeps the field of the other state.
    run(&mut machine, Input::Command(Command::Leave));

    assert_eq!(machine.state(), Some(&State::Idle));
    assert_eq!(machine.dock_a.state(), None);
    assert_eq!(machine.dock_b.state(), None);
}

// MARK: Reset

/// The trace of the entry of `DockA` with the target of its function from
/// `Idle`, for a pump that starts at its default.
const ENTER_A_BY_DEFAULT: [&str; 8] = [
    "idle.event",
    "idle.exit",
    "entry_a",
    "group.entry",
    "a.entry",
    "child.initial",
    "region.entry",
    "leaf.entry",
];

// sotu[verify lifecycle.reset]
#[test]
fn a_reset_clears_the_history_of_the_pump_of_a_submachine_state_that_is_not_active() {
    let mut machine = left_with_the_pump_in_side();

    let reset_trace = reset(&mut machine);

    assert_eq!(machine.dock_a.state(), None);

    let enter = run(&mut machine, Input::Command(Command::EnterA));

    assert_eq!(reset_trace, ["idle.entry"]);
    // Without the reset, the pump resumes in `Side` and does not enter `Leaf`.
    assert_eq!(enter, ENTER_A_BY_DEFAULT);
    assert_eq!(machine.state(), Some(&State::DockA));
    assert_eq!(machine.dock_a.state(), Some(&pump::State::Leaf));
    // The reset keeps the data of the pump, which counted the first entry of
    // `Leaf`.
    assert_eq!(machine.dock_a.entered, 2);
}

// sotu[verify lifecycle.reset]
#[test]
fn a_reset_clears_the_history_of_the_pump_of_the_active_submachine_state() {
    let (mut machine, _) = init(Bay::default());

    run(&mut machine, Input::Command(Command::EnterA));
    run(&mut machine, Input::Step(Step));
    // The pump leaves `Region` and stays active in `Idle`. `Region` records
    // `Side` for its history.
    let to_idle = run(&mut machine, Input::Conflict(Conflict));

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
    assert_eq!(machine.state(), Some(&State::DockA));
    assert_eq!(machine.dock_a.state(), Some(&pump::State::Idle));

    let reset_trace = reset(&mut machine);

    assert_eq!(machine.dock_a.state(), None);

    let enter = run(&mut machine, Input::Command(Command::EnterA));

    assert_eq!(reset_trace, ["idle.entry"]);
    assert_eq!(enter, ENTER_A_BY_DEFAULT);
    assert_eq!(machine.state(), Some(&State::DockA));
    assert_eq!(machine.dock_a.state(), Some(&pump::State::Leaf));
}
