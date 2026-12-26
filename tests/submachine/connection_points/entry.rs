//! Tests of a generated parent that enters a generated child through an entry
//! point of the child.
//!
//! The scenarios run in each combination of modes, with the same steps and the
//! same expected traces.

use sotu::{Response, Termination};

use super::door;
use super::hall::{Hall, Input, State};
use super::rig::{init, run, send};
use crate::signal::{Command, Knock, Point};

// sotu[verify submachine.modes]
#[test]
fn the_default_entry_of_the_child_runs_its_initial_transition() {
    let (mut machine, _) = init(Hall::default());

    let (result, trace) = send(&mut machine, Input::Command(Command::Enter));

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    assert_eq!(
        trace,
        [
            "lobby.event",
            "lobby.exit",
            "enter",
            "doorway.entry",
            "door.initial",
            "front.entry",
            "front.initial",
            "closed.entry"
        ]
    );
    assert_eq!(machine.state(), Some(&State::Doorway));
    assert_eq!(machine.door.state(), Some(&door::State::Closed));
}

// uml[verify sm.sub.entry-point-regions]
#[test]
fn an_entry_point_runs_the_entry_behavior_of_the_submachine_state_before_the_entry_point_effect() {
    let (mut machine, _) = init(Hall::default());

    let (result, trace) = send(&mut machine, Input::Command(Command::EnterAjar));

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
    let (mut machine, _) = init(Hall::default());

    let trace = run(&mut machine, Input::Command(Command::EnterLocked));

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
    let (mut machine, _) = init(Hall::default());

    run(&mut machine, Input::Command(Command::EnterAjar));
    let (result, trace) = send(&mut machine, Input::Knock(Knock));

    // The door leaves the event unhandled, so the handler of the submachine
    // state sees it, and that handler leaves it unhandled too.
    assert!(matches!(result, Ok(Response::Discarded)), "{result:?}");
    assert_eq!(trace, ["ajar.event", "doorway.event"]);
}

// uml[verify sm.sub.submachine-exit]
#[test]
fn leaving_the_submachine_state_exits_the_state_that_the_entry_point_entered() {
    let (mut machine, _) = init(Hall::default());

    run(&mut machine, Input::Command(Command::EnterAjar));
    let trace = run(&mut machine, Input::Command(Command::Leave));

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
    let (mut machine, _) = init(Hall::default());

    run(&mut machine, Input::Command(Command::EnterLocked));
    run(&mut machine, Input::Command(Command::Leave));
    let trace = run(&mut machine, Input::Command(Command::Enter));

    assert_eq!(
        trace,
        [
            "lobby.event",
            "lobby.exit",
            "enter",
            "doorway.entry",
            "door.initial",
            "front.entry",
            "front.initial",
            "closed.entry"
        ]
    );
}

// MARK: Targets of the entry points

// uml[verify sm.entry.entry-point-default-entry]
// uml[verify sm.sub.entry-via-initial]
#[test]
fn an_entry_point_that_returns_the_initial_target_gives_the_default_entry() {
    let (mut machine, _) = init(Hall::default());

    let (result, trace) = send(
        &mut machine,
        Input::Command(Command::EnterAt(Point::Initial)),
    );

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    // The trace is that of the default entry, apart from the effect of the hall.
    assert_eq!(
        trace,
        [
            "lobby.event",
            "lobby.exit",
            "enter.at",
            "doorway.entry",
            "door.initial",
            "front.entry",
            "front.initial",
            "closed.entry"
        ]
    );
    assert_eq!(machine.state(), Some(&State::Doorway));
    assert_eq!(machine.door.state(), Some(&door::State::Closed));
}

#[test]
fn an_entry_point_to_a_history_without_a_record_enters_the_default_history_target() {
    let (mut machine, _) = init(Hall::default());

    let (result, trace) = send(
        &mut machine,
        Input::Command(Command::EnterAt(Point::Recall)),
    );

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    assert_eq!(
        trace,
        [
            "lobby.event",
            "lobby.exit",
            "enter.at",
            "doorway.entry",
            "door.recall",
            "frame.entry",
            "frame.default",
            "hinge.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Doorway));
    assert_eq!(machine.door.state(), Some(&door::State::Hinge));
}

#[test]
fn an_entry_point_to_a_history_restores_the_leaf_that_the_last_exit_recorded() {
    let (mut machine, _) = init(Hall::default());

    let entered = run(&mut machine, Input::Command(Command::EnterAt(Point::Latch)));
    let left = run(&mut machine, Input::Command(Command::Leave));
    let (result, restored) = send(
        &mut machine,
        Input::Command(Command::EnterAt(Point::Recall)),
    );

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");

    // The entry point to a state in a composite state runs no initial transition.
    assert_eq!(
        entered,
        [
            "lobby.event",
            "lobby.exit",
            "enter.at",
            "doorway.entry",
            "door.latch",
            "frame.entry",
            "latch.entry",
        ]
    );
    assert_eq!(
        left,
        [
            "doorway.event",
            "latch.exit",
            "frame.exit",
            "doorway.exit",
            "leave",
            "lobby.entry",
        ]
    );
    // The restored leaf enters without a default effect.
    assert_eq!(
        restored,
        [
            "lobby.event",
            "lobby.exit",
            "enter.at",
            "doorway.entry",
            "door.recall",
            "frame.entry",
            "latch.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Doorway));
    assert_eq!(machine.door.state(), Some(&door::State::Latch));
}

#[test]
fn an_entry_point_to_a_choice_resolves_the_choice_inside_the_child() {
    let (mut machine, _) = init(Hall::default());

    let (result, trace) = send(&mut machine, Input::Command(Command::EnterAt(Point::Route)));

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");

    assert_eq!(
        trace,
        [
            "lobby.event",
            "lobby.exit",
            "enter.at",
            "doorway.entry",
            "door.route",
            "door.choice",
            "door.picked",
            "frame.entry",
            "latch.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Doorway));
    assert_eq!(machine.door.state(), Some(&door::State::Latch));
}

#[test]
fn an_entry_point_to_the_terminate_pseudostate_ends_the_root_machine() {
    let (mut machine, _) = init(Hall::default());

    let (result, trace) = send(&mut machine, Input::Command(Command::EnterAt(Point::Stop)));

    assert!(matches!(result, Ok(Response::Terminated)), "{result:?}");
    // The effect of the entry point runs, and no exit behavior runs.
    assert_eq!(
        trace,
        [
            "lobby.event",
            "lobby.exit",
            "enter.at",
            "doorway.entry",
            "door.stop",
        ]
    );
    assert_eq!(machine.state(), None);
    assert!(!machine.is_poisoned());
    assert!(matches!(
        machine.termination(),
        Some(Termination::Terminated)
    ));
}
