//! Tests of the order of behaviors when a parent enters the child of a
//! submachine state through an entry point.

use sotu::Response;

use super::middle::{self, Point};
use super::top::{Input, State, Top};
use super::{init, run, send};
use crate::inner;

// uml[verify sm.entry.entry-point-effect-after-entry]
// uml[verify sm.entry.entry-point-behavior-sequence]
// uml[verify sm.sub.entry-point-regions]
// uml[verify sm.sub.entry-reference-target]
#[test]
fn an_entry_point_to_a_state_in_a_composite_state_skips_every_initial_transition() {
    let (mut machine, _) = init(Top::default());

    let (result, trace) = send(&mut machine, Input::Via(Point::Core));

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    // The initial effect of the child and the one of `Shell` do not run.
    assert_eq!(
        trace,
        [
            "idle.event",
            "idle.exit",
            "top.incoming",
            "frame.entry",
            "dock.entry",
            "point.core",
            "shell.entry",
            "core.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Dock));
    assert_eq!(machine.middle.state(), Some(&middle::State::Core));
}

#[test]
fn an_entry_point_to_a_composite_state_runs_the_initial_transition_of_that_state() {
    let (mut machine, _) = init(Top::default());

    let (result, trace) = send(&mut machine, Input::Via(Point::Shell));

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    // The initial effect of the child does not run, and the one of `Shell` does.
    assert_eq!(
        trace,
        [
            "idle.event",
            "idle.exit",
            "top.incoming",
            "frame.entry",
            "dock.entry",
            "point.shell",
            "shell.entry",
            "shell.initial",
            "core.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Dock));
    assert_eq!(machine.middle.state(), Some(&middle::State::Core));
}

#[test]
fn an_entry_point_to_a_history_without_a_record_enters_the_default_history_target() {
    let (mut machine, _) = init(Top::default());

    let (result, trace) = send(&mut machine, Input::Via(Point::Recall));

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    assert_eq!(
        trace,
        [
            "idle.event",
            "idle.exit",
            "top.incoming",
            "frame.entry",
            "dock.entry",
            "point.recall",
            "shell.entry",
            "shell.default",
            "core.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Dock));
    assert_eq!(machine.middle.state(), Some(&middle::State::Core));
}

#[test]
fn an_entry_point_to_a_history_restores_the_leaf_that_the_last_exit_recorded() {
    let (mut machine, _) = init(Top::default());

    run(&mut machine, Input::Via(Point::Edge));
    let left = run(&mut machine, Input::Leave);
    let (result, trace) = send(&mut machine, Input::Via(Point::Recall));

    // The exit of the child records `Edge` in the history of the parent.
    assert_eq!(
        left,
        [
            "edge.exit",
            "shell.exit",
            "dock.exit",
            "frame.exit",
            "top.leave",
            "idle.entry",
        ]
    );
    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    // The restored leaf enters without an initial effect or a default effect.
    assert_eq!(
        trace,
        [
            "idle.event",
            "idle.exit",
            "top.incoming",
            "frame.entry",
            "dock.entry",
            "point.recall",
            "shell.entry",
            "edge.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Dock));
    assert_eq!(machine.middle.state(), Some(&middle::State::Edge));
}

#[test]
fn an_entry_point_to_a_choice_resolves_the_choice_inside_the_child() {
    let (mut machine, _) = init(Top::default());

    let (result, trace) = send(&mut machine, Input::Via(Point::Route));

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    assert_eq!(
        trace,
        [
            "idle.event",
            "idle.exit",
            "top.incoming",
            "frame.entry",
            "dock.entry",
            "point.route",
            "route.choice",
            "route.edge",
            "shell.entry",
            "edge.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Dock));
    assert_eq!(machine.middle.state(), Some(&middle::State::Edge));
}

#[test]
fn an_entry_point_that_goes_to_a_submachine_state_enters_through_both_levels() {
    let (mut machine, _) = init(Top::default());

    let (result, trace) = send(&mut machine, Input::Via(Point::Inner));

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    // The entry behaviors run from the outer to the inner submachine state, and
    // each level runs the effect of its entry point after them.
    assert_eq!(
        trace,
        [
            "idle.event",
            "idle.exit",
            "top.incoming",
            "frame.entry",
            "dock.entry",
            "point.inner",
            "slot.entry",
            "inner.point",
            "away.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Dock));
    assert_eq!(machine.middle.state(), Some(&middle::State::Slot));
    assert_eq!(machine.middle.inner.state(), Some(&inner::State::Away));
}

// uml[verify sm.entry.entry-point-default-entry]
// uml[verify sm.sub.entry-via-initial]
#[test]
fn an_entry_point_that_returns_the_initial_target_gives_the_default_entry() {
    let (mut through, _) = init(Top::default());
    let (mut by_default, _) = init(Top::default());

    let (through_result, through_trace) = send(&mut through, Input::Via(Point::Initial));
    let (default_result, default_trace) = send(&mut by_default, Input::Default);

    let expected = [
        "idle.event",
        "idle.exit",
        "top.incoming",
        "frame.entry",
        "dock.entry",
        "middle.initial",
        "shell.entry",
        "shell.initial",
        "core.entry",
    ];

    assert!(
        matches!(through_result, Ok(Response::Transitioned)),
        "{through_result:?}"
    );
    assert!(
        matches!(default_result, Ok(Response::Transitioned)),
        "{default_result:?}"
    );
    assert_eq!(through_trace, expected);
    assert_eq!(default_trace, expected);
    assert_eq!(through.state(), by_default.state());
}
