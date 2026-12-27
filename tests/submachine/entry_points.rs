//! Tests of a generated parent that enters a generated child through an entry
//! point of the child.
//!
//! The scenarios run in each combination of modes, with the same steps and the
//! same expected traces.

use sotu::{Response, Termination};

use super::connection_points::door;
use super::connection_points::hall::{Hall, Input, State};
use super::rig::{init, run, send};
use crate::signal::{Command, Point};

// uml[verify sm.entry.entry-point-default-entry]
// uml[verify sm.sub.entry-via-initial]
#[test]
fn an_entry_point_that_returns_the_initial_target_gives_the_default_entry() {
    let (mut machine, _) = init(Hall::default());

    let by_default = run(&mut machine, Input::Command(Command::Enter));
    run(&mut machine, Input::Command(Command::Leave));
    let (result, trace) = send(
        &mut machine,
        Input::Command(Command::EnterAt(Point::Initial)),
    );

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    assert_eq!(
        by_default,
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
