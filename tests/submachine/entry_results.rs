//! Tests of each result that the entry of a submachine state can have when the
//! target was made with `Target::submachine`.
//!
//! The parent enters a submachine state through the same function for a value
//! of `State` and for an entry value. The tests in the other files reach each
//! result through a value of `State`. These tests reach the same results, with
//! the same traces, through an entry value.

use sotu::{Failure, Response, Submachine, Termination};

use super::child::{self, Child};
use super::parent::{Error, Input, Parent, State};
use super::{init, run, send};

#[test]
fn an_entry_target_enters_a_child_that_completes_in_the_same_step() {
    let mut parent = Parent::default();
    parent.dock_a.quick = true;
    let (mut machine, _) = init(parent);

    let (result, trace) = send(&mut machine, Input::EntryA);

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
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
            "leaf.completion",
            "leaf.exit",
            "region.exit",
            "child.finish",
            "a.completion",
            "a.exit",
            "group.exit",
            "a.completed",
            "idle.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Idle));
}

#[test]
fn an_entry_target_enters_a_child_that_is_final_and_has_no_completion_function() {
    let mut parent = Parent::default();
    parent.dock_b.quick = true;
    let (mut machine, _) = init(parent);

    let (result, trace) = send(&mut machine, Input::EntryB);

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    assert_eq!(
        trace,
        [
            "idle.event",
            "idle.exit",
            "entry_b",
            "b.entry",
            "child.initial",
            "region.entry",
            "leaf.entry",
            "leaf.completion",
            "leaf.exit",
            "region.exit",
            "child.finish",
        ]
    );
    assert_eq!(machine.state(), Some(&State::DockB));
    assert_eq!(machine.dock_b.state(), Some(&child::State::Done));
}

#[test]
fn an_entry_target_whose_child_ends_the_machine_ends_the_root_machine() {
    let parent = Parent {
        dock_a: Submachine::new(Child {
            stop_on_completion: true,
            ..Child::default()
        }),
        ..Parent::default()
    };
    let (mut machine, _) = init(parent);

    let (result, trace) = send(&mut machine, Input::EntryA);

    assert!(matches!(result, Ok(Response::Terminated)), "{result:?}");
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
            "leaf.completion",
            "child.stop",
        ]
    );
    assert_eq!(machine.state(), None);
    assert!(!machine.is_poisoned());
    assert!(matches!(
        machine.termination(),
        Some(Termination::Terminated)
    ));
}

#[test]
fn a_failing_entry_behavior_of_the_child_fails_the_transition_of_an_entry_target() {
    let mut parent = Parent::default();
    parent.dock_a.recoverable = true;
    parent.dock_a.fail_entry = true;
    parent.recoverable = true;
    let (mut machine, _) = init(parent);

    let (result, trace) = send(&mut machine, Input::EntryA);

    let Err(Failure::Execution(failed)) = result else {
        panic!("{result:?}");
    };

    // The parent recovers, also if the child has a recovery function.
    assert_eq!(failed.error, Error::Child(child::Error::Entry));
    assert!(failed.recovered);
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
            "parent.recovery",
            "idle.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Idle));
}

#[test]
fn a_failing_completion_function_of_the_child_keeps_the_entered_leaf_of_an_entry_target() {
    let parent = Parent {
        dock_a: Submachine::new(Child {
            fail_completion: Some(child::State::Leaf),
            ..Child::default()
        }),
        ..Parent::default()
    };
    let (mut machine, _) = init(parent);

    let (result, trace) = send(&mut machine, Input::EntryA);

    let Err(Failure::Completion { error }) = result else {
        panic!("{result:?}");
    };

    assert_eq!(error, Error::Child(child::Error::Completion));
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
            "leaf.completion",
        ]
    );
    assert_eq!(machine.state(), Some(&State::DockA));
    assert_eq!(machine.dock_a.state(), Some(&child::State::Leaf));
    assert!(!machine.is_poisoned());
    assert!(machine.termination().is_none());

    // The completion event is consumed: the next event does not raise it again.
    let next = run(&mut machine, Input::A(child::Input::Common));

    assert_eq!(next, ["leaf.event"]);
}
