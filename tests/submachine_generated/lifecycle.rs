//! Tests of the history of a generated child, which the parent keeps in its
//! generated history.
//!
//! The scenarios run in each combination of modes, with the same steps and the
//! same expected traces.

use sotu::Response;

use super::bay::{Bay, Command, Input, State};
use super::pump::{self, Step};
use super::rig::{StateMachine, init_bay, run_bay, send_bay};

/// Returns a bay that left `DockA` while the pump was in `Side`.
fn left_with_the_pump_in_side() -> StateMachine<Bay> {
    let (mut machine, _) = init_bay(Default::default());

    run_bay(&mut machine, Input::Command(Command::EnterA));
    run_bay(&mut machine, Input::Step(Step));

    assert_eq!(machine.state(), Some(&State::DockA(pump::State::Side)));

    run_bay(&mut machine, Input::Command(Command::Leave));

    assert_eq!(machine.state(), Some(&State::Idle));

    machine
}

#[test]
fn the_target_of_a_submachine_state_resumes_the_child_where_its_own_history_says() {
    let mut machine = left_with_the_pump_in_side();

    let (result, trace) = send_bay(&mut machine, Input::Command(Command::EnterA));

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
    assert_eq!(machine.state(), Some(&State::DockA(pump::State::Side)));
}

#[test]
fn a_history_target_of_the_parent_that_restores_a_submachine_state_enters_its_child_by_default() {
    let mut machine = left_with_the_pump_in_side();

    let (result, trace) = send_bay(&mut machine, Input::Command(Command::ToGroupHistory));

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
    assert_eq!(machine.state(), Some(&State::DockA(pump::State::Side)));
}
