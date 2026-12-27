//! Tests of an event that a generated composite state handles around a
//! generated submachine state.
//!
//! The scenarios run in each combination of modes, with the same steps and the
//! same expected traces.

use sotu::Response;

use super::rig::{init, run, send};
use super::states::bay::{Bay, Command, Input, State};
use super::states::pump::{self, Step};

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
