//! Tests of a generated parent that enters a generated child through an entry
//! point of the child.
//!
//! The scenarios run in each combination of modes, with the same steps and the
//! same expected traces.

use sotu::Response;

use super::door;
use super::hall::{Hall, Input, State};
use super::rig::{init_hall, run_hall, send_hall};
use crate::signal::{Command, Knock};

// sotu[verify submachine.modes]
#[test]
fn the_default_entry_of_the_child_runs_its_initial_transition() {
    let (mut machine, _) = init_hall(Hall::default());

    let (result, trace) = send_hall(&mut machine, Input::Command(Command::Enter));

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    assert_eq!(
        trace,
        [
            "lobby.event",
            "lobby.exit",
            "enter",
            "doorway.entry",
            "closed.entry"
        ]
    );
    assert_eq!(machine.state(), Some(&State::Doorway));
    assert_eq!(machine.door.state(), Some(&door::State::Closed));
}

// uml[verify sm.sub.entry-point-regions]
#[test]
fn an_entry_point_runs_the_entry_behavior_of_the_submachine_state_before_the_entry_point_effect() {
    let (mut machine, _) = init_hall(Hall::default());

    let (result, trace) = send_hall(&mut machine, Input::Command(Command::EnterAjar));

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    // The initial transition of the door does not run, and its state `Closed`
    // never enters.
    assert_eq!(
        trace,
        [
            "lobby.event",
            "lobby.exit",
            "enter.ajar",
            "doorway.entry",
            "door.ajar",
            "ajar.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Doorway));
    assert_eq!(machine.door.state(), Some(&door::State::Ajar));
}

// uml[verify sm.sub.entry-point-kind]
// uml[verify sm.sub.connection-point-reference]
#[test]
fn each_entry_point_enters_the_state_that_its_function_returns() {
    let (mut machine, _) = init_hall(Hall::default());

    let trace = run_hall(&mut machine, Input::Command(Command::EnterLocked));

    assert_eq!(
        trace,
        [
            "lobby.event",
            "lobby.exit",
            "enter.locked",
            "doorway.entry",
            "door.locked",
            "locked.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Doorway));
    assert_eq!(machine.door.state(), Some(&door::State::Locked));
}

#[test]
fn a_child_that_the_parent_entered_through_an_entry_point_handles_its_events() {
    let (mut machine, _) = init_hall(Hall::default());

    run_hall(&mut machine, Input::Command(Command::EnterAjar));
    let (result, trace) = send_hall(&mut machine, Input::Knock(Knock));

    // The door leaves the event unhandled, so the handler of the submachine
    // state sees it, and that handler leaves it unhandled too.
    assert!(matches!(result, Ok(Response::Discarded)), "{result:?}");
    assert_eq!(trace, ["ajar.event", "doorway.event"]);
}

// uml[verify sm.sub.submachine-exit]
#[test]
fn leaving_the_submachine_state_exits_the_state_that_the_entry_point_entered() {
    let (mut machine, _) = init_hall(Hall::default());

    run_hall(&mut machine, Input::Command(Command::EnterAjar));
    let trace = run_hall(&mut machine, Input::Command(Command::Leave));

    assert_eq!(
        trace,
        [
            "doorway.event",
            "ajar.exit",
            "doorway.exit",
            "leave",
            "lobby.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Lobby));
}

#[test]
fn a_child_that_the_parent_left_starts_again_at_its_default_entry() {
    let (mut machine, _) = init_hall(Hall::default());

    run_hall(&mut machine, Input::Command(Command::EnterLocked));
    run_hall(&mut machine, Input::Command(Command::Leave));
    let trace = run_hall(&mut machine, Input::Command(Command::Enter));

    assert_eq!(
        trace,
        [
            "lobby.event",
            "lobby.exit",
            "enter",
            "doorway.entry",
            "closed.entry"
        ]
    );
}
