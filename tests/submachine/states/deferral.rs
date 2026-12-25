//! Tests of the deferral of an event by a generated child.
//!
//! The scenarios run in each combination of modes, with the same steps and the
//! same expected traces.

use sotu::Response;

use super::bay::{Command, Input, State};
use super::pump::{self, Wait};
use super::rig::{init_bay, run_bay, send_bay};

#[test]
fn an_event_that_the_child_defers_returns_to_the_caller_as_the_event_of_the_parent() {
    let (mut machine, _) = init_bay(Default::default());

    run_bay(&mut machine, Input::Command(Command::EnterA));
    let (result, trace) = send_bay(&mut machine, Input::Wait(Wait(7)));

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
