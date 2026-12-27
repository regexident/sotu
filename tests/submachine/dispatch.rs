//! Tests of how an event reaches a generated child and comes back: the child
//! handles it or defers it, or a state of the parent handles it.
//!
//! The scenarios run in each combination of modes, with the same steps and the
//! same expected traces.

use sotu::Response;

use super::rig::{init, run, send};
use super::states::bay::{Bay, Command, Input, State};
use super::states::door;
use super::states::pump::{self, Step, Wait};
use super::states::signal::{self, Close, Open};
use super::states::washer::{self, Washer};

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

#[test]
fn an_event_that_the_child_defers_returns_to_the_caller_as_the_event_of_the_parent() {
    let (mut machine, _) = init(Bay::default());

    run(&mut machine, Input::Command(Command::EnterA));
    let (result, trace) = send(&mut machine, Input::Wait(Wait(7)));

    let Ok(Response::Deferred(event)) = result else {
        panic!("{result:?}");
    };

    // The event has the type of the parent and keeps its payload.
    assert_eq!(event, Input::Wait(Wait(7)));
    // Neither the handler of the submachine state nor the handler of the
    // composite state runs, and the configuration stays as it was.
    assert_eq!(trace, ["leaf.event"]);
    assert_eq!(machine.state(), Some(&State::DockA));
    assert_eq!(machine.dock_a.state(), Some(&pump::State::Leaf));
}

// sotu[verify submachine.modes]
#[test]
fn an_event_of_the_child_is_handled_inside_the_child_and_the_parent_shows_the_new_leaf() {
    let (mut machine, _) = init(Washer::default());

    run(&mut machine, washer::Input::Command(signal::Command::Fill));

    let (result, trace) = send(&mut machine, washer::Input::Open(Open));

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    // The handler of the submachine state does not run.
    assert_eq!(
        trace,
        ["closed.event", "closed.exit", "open", "opened.entry"]
    );
    assert_eq!(machine.state(), Some(&washer::State::Loading));
    assert_eq!(machine.door.state(), Some(&door::State::Opened));

    let trace = run(&mut machine, washer::Input::Close(Close));

    assert_eq!(
        trace,
        ["opened.event", "opened.exit", "close", "closed.entry"]
    );
    assert_eq!(machine.state(), Some(&washer::State::Loading));
    assert_eq!(machine.door.state(), Some(&door::State::Closed));
}
