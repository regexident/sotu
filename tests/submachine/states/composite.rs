//! Tests of a generated submachine state that a generated composite state
//! contains.
//!
//! The scenarios run in each combination of modes, with the same steps and the
//! same expected traces.

use sotu::Response;

use super::bay::{Command, Input, State};
use super::pump;
use super::rig::{init_bay, run_bay, send_bay};

#[test]
fn the_target_of_a_submachine_state_in_a_composite_state_enters_the_composite_state_first() {
    let (mut machine, _) = init_bay(Default::default());

    let (result, trace) = send_bay(&mut machine, Input::Command(Command::EnterA));

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    // The entry of the composite state comes before the entry of the
    // submachine state, and the child starts after both.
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
    assert_eq!(machine.dock_a.state(), Some(&pump::State::Leaf));
}

#[test]
fn leaving_the_composite_state_exits_the_child_then_the_submachine_state_then_the_composite_state()
{
    let (mut machine, _) = init_bay(Default::default());

    run_bay(&mut machine, Input::Command(Command::EnterA));
    let (result, trace) = send_bay(&mut machine, Input::Command(Command::Leave));

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    // The handler of the submachine state declines the command, and the
    // composite state takes the transition.
    assert_eq!(
        trace,
        [
            "a.event",
            "group.event",
            "leaf.exit",
            "region.exit",
            "a.exit",
            "group.exit",
            "leave",
            "idle.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Idle));
}
