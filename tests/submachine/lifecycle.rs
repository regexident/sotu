//! Tests of what a generated parent keeps for its children between the
//! activations of its submachine states: the history of a child, which the field
//! of the child holds, and the data of a child. A submachine state that the
//! child leaves through an exit point is recorded by the history around it.
//!
//! The scenarios run in each combination of modes, with the same steps and the
//! same expected traces.

use sotu::Response;

use super::connection_points::{gate, pier};
use super::rig::{StateMachine, init, run, send};
use super::states::bay::{Bay, Command, Input, State};
use super::states::pump::{self, Step};
use crate::signal::{Berthing, Go, Shut};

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

// uml[verify sm.pseudo.deep-history-restores]
// sotu[verify history.record+3]
#[test]
fn a_deep_history_restores_the_submachine_state_that_a_direct_exit_left() {
    let (mut machine, _) = init(pier::Pier::default());

    run(&mut machine, pier::Input::Berthing(Berthing::Slip));
    let (result, trace) = send(&mut machine, pier::Input::Go(Go));

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    assert_eq!(machine.state(), Some(&pier::State::Landing));
    assert_eq!(
        trace,
        [
            "open.event",
            "open.exit",
            "gate.go",
            "slip.exit",
            "jetty.exit",
            "mole.exit",
            "pier.land",
        ]
    );
    assert_eq!(machine.slip.state(), None);

    let trace = run(&mut machine, pier::Input::Berthing(Berthing::Mole));

    // The deep history enters `Jetty` and `Slip`, and it skips the initial
    // transitions of `Mole` and `Jetty`.
    assert_eq!(
        trace,
        [
            "landing.event",
            "to_mole",
            "mole.entry",
            "jetty.entry",
            "slip.entry",
            "open.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&pier::State::Slip));
    assert_eq!(machine.slip.state(), Some(&gate::State::Open));
}

// sotu[verify submachine.record]
#[test]
fn a_deep_history_restores_the_leaf_that_a_child_left_for_an_initial_transition_to_an_exit_point() {
    let (mut machine, _) = init(pier::Pier::default());

    run(&mut machine, pier::Input::Berthing(Berthing::Slip));
    run(&mut machine, pier::Input::Shut(Shut));
    let (result, trace) = send(&mut machine, pier::Input::Shut(Shut));

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    // The gate enters `Vent`, whose initial transition goes to the exit point.
    // The leaf `Shut` is gone before the exit point is reached.
    assert_eq!(
        trace,
        [
            "shut.event",
            "shut.exit",
            "gate.air",
            "vent.entry",
            "vent.exit",
            "gate.vent",
            "slip.exit",
            "jetty.exit",
            "mole.exit",
            "pier.land",
        ]
    );
    assert_eq!(machine.state(), Some(&pier::State::Landing));
    assert_eq!(machine.slip.state(), None);

    let trace = run(&mut machine, pier::Input::Berthing(Berthing::Mole));

    // The record of the gate is `Shut`, which the step left first.
    assert_eq!(
        trace,
        [
            "landing.event",
            "to_mole",
            "mole.entry",
            "jetty.entry",
            "slip.entry",
            "shut.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&pier::State::Slip));
    assert_eq!(machine.slip.state(), Some(&gate::State::Shut));
}

// sotu[verify submachine.record]
#[test]
fn a_history_that_a_continuation_reaches_restores_the_leaf_that_the_child_left_in_the_same_step() {
    let (mut machine, _) = init(pier::Pier::default());

    run(&mut machine, pier::Input::Berthing(Berthing::Slip));
    run(&mut machine, pier::Input::Shut(Shut));
    let (result, trace) = send(&mut machine, pier::Input::Go(Go));

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    // A choice of the gate picks the exit point, and a choice of the pier
    // returns the deep history of `Mole`. The history holds `Slip`, and the gate
    // resumes in `Shut`, which the same step left. No effect of an initial
    // transition runs.
    assert_eq!(
        trace,
        [
            "shut.event",
            "shut.exit",
            "gate.turn",
            "gate.choice",
            "gate.back",
            "slip.exit",
            "jetty.exit",
            "mole.exit",
            "pier.back",
            "pier.choice",
            "pier.return",
            "mole.entry",
            "jetty.entry",
            "slip.entry",
            "shut.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&pier::State::Slip));
    assert_eq!(machine.slip.state(), Some(&gate::State::Shut));
}

// uml[verify sm.pseudo.deep-history-restores]
// sotu[verify submachine.record+1]
#[test]
fn a_deep_history_restores_the_leaf_of_a_child_that_a_transition_of_the_parent_exited() {
    let (mut machine, _) = init(pier::Pier::default());

    run(&mut machine, pier::Input::Berthing(Berthing::Slip));
    run(&mut machine, pier::Input::Shut(Shut));

    assert_eq!(machine.slip.state(), Some(&gate::State::Shut));

    let trace = run(&mut machine, pier::Input::Berthing(Berthing::Cast));

    assert_eq!(
        trace,
        [
            "shut.exit",
            "slip.exit",
            "jetty.exit",
            "mole.exit",
            "cast_off",
        ]
    );
    assert_eq!(machine.slip.state(), None);

    let trace = run(&mut machine, pier::Input::Berthing(Berthing::Mole));

    // `Shut` is not the initial state of the gate, and no effect of the gate
    // runs.
    assert_eq!(
        trace,
        [
            "landing.event",
            "to_mole",
            "mole.entry",
            "jetty.entry",
            "slip.entry",
            "shut.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&pier::State::Slip));
    assert_eq!(machine.slip.state(), Some(&gate::State::Shut));
}
