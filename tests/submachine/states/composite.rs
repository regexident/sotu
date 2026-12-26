//! Tests of a generated submachine state that a generated composite state
//! contains, and of an event that the composite state handles.
//!
//! The scenarios run in each combination of modes, with the same steps and the
//! same expected traces.

use sotu::Response;

use super::bay::{Bay, Command, Input, State};
use super::pump::{self, Step};
use super::rig::{init, run, send};

#[test]
fn the_target_of_a_submachine_state_in_a_composite_state_enters_the_composite_state_first() {
    let (mut machine, _) = init(Bay::default());

    let (result, trace) = send(&mut machine, Input::Command(Command::EnterA));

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
    let (mut machine, _) = init(Bay::default());

    run(&mut machine, Input::Command(Command::EnterA));
    let (result, trace) = send(&mut machine, Input::Command(Command::Leave));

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

#[test]
fn a_composite_state_of_the_parent_consumes_an_event_that_the_child_gave_back() {
    let (mut machine, _) = init(Bay::default());

    run(&mut machine, Input::Command(Command::EnterA));
    run(&mut machine, Input::Step(Step));
    let (result, trace) = send(&mut machine, Input::Step(Step));

    // The pump has no transition for the event in `Side`, and the submachine
    // state leaves it unhandled.
    assert!(matches!(result, Ok(Response::Consumed)), "{result:?}");
    assert_eq!(
        trace,
        ["side.event", "region.event", "a.event", "group.event"]
    );
    assert_eq!(machine.state(), Some(&State::DockA));
    assert_eq!(machine.dock_a.state(), Some(&pump::State::Side));
}
