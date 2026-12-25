//! Tests of the priority of conflicting transitions across the boundary of a
//! generated submachine state.
//!
//! The event `Conflict` makes a transition in the leaf of the pump, in the
//! composite state of the pump, in the submachine state and in the composite
//! state of the bay. The transition of the nearest state fires. The transitions
//! of the other states do not run. The scenarios run in each combination of
//! modes, with the same steps and the same expected traces.

use sotu::Response;

use super::bay::{Command, Input, State};
use super::pump::{self, Conflict, Step};
use super::rig::{init_bay, run_bay, send_bay};

#[test]
fn the_transition_of_the_leaf_of_the_child_fires_before_each_containing_state() {
    let (mut machine, _) = init_bay(Default::default());

    run_bay(&mut machine, Input::Command(Command::EnterA));
    let (result, trace) = send_bay(&mut machine, Input::Conflict(Conflict));

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    assert_eq!(
        trace,
        ["leaf.event", "leaf.exit", "child.conflict", "side.entry"]
    );
    assert_eq!(machine.state(), Some(&State::DockA));
    assert_eq!(machine.dock_a.state(), Some(&pump::State::Side));
}

#[test]
fn the_transition_of_a_composite_state_of_the_child_fires_before_the_submachine_state() {
    let (mut machine, _) = init_bay(Default::default());

    run_bay(&mut machine, Input::Command(Command::EnterA));
    run_bay(&mut machine, Input::Step(Step));
    let (result, trace) = send_bay(&mut machine, Input::Conflict(Conflict));

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    // `Side` has no transition for the event, so that the composite state of
    // the pump answers before the submachine state does.
    assert_eq!(
        trace,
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
}

#[test]
fn the_transition_of_the_submachine_state_fires_before_a_composite_state_of_the_parent() {
    let (mut machine, _) = init_bay(Default::default());

    run_bay(&mut machine, Input::Command(Command::EnterA));
    run_bay(&mut machine, Input::Step(Step));
    // The pump is now in `Idle`, which is not in a composite state.
    run_bay(&mut machine, Input::Conflict(Conflict));
    let (result, trace) = send_bay(&mut machine, Input::Conflict(Conflict));

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    // The pump has no transition for the event in `Idle`, so that the handler
    // of the submachine state answers before the composite state does.
    assert_eq!(
        trace,
        [
            "idle.event",
            "a.event",
            "idle.exit",
            "a.exit",
            "group.exit",
            "a.conflict",
            "idle.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Idle));
}
