//! Tests of a completion function of the child that fails.
//!
//! The parent returns the error of the completion function. The submachine
//! state stays active and holds the leaf that the child entered last.

use sotu::{Failure, Submachine};

use super::child::{self, Child, Input as ChildInput};
use super::parent::{Error, Input, Parent, State};
use super::{init, run, send};

/// Returns a parent whose child fails in the completion function of `state`.
fn failing_in(state: child::State) -> Parent {
    Parent {
        dock_a: Submachine::new(Child {
            fail_completion: Some(state),
            ..Child::default()
        }),
        ..Parent::default()
    }
}

// sotu[verify error.completion]
#[test]
fn a_failing_completion_function_while_the_parent_enters_the_child_keeps_the_entered_leaf() {
    let (mut machine, _) = init(failing_in(child::State::Leaf));

    let (result, trace) = send(&mut machine, Input::ToA);

    let Err(Failure::Completion { error }) = result else {
        panic!("{result:?}");
    };

    assert_eq!(error, Error::Child(child::Error::Completion));
    assert_eq!(
        trace,
        [
            "idle.event",
            "idle.exit",
            "to_a",
            "group.entry",
            "a.entry",
            "child.initial",
            "region.entry",
            "leaf.entry",
            "leaf.completion",
        ]
    );
    // The submachine state is active and holds the leaf that the child entered.
    assert_eq!(machine.state(), Some(&State::DockA));
    assert_eq!(machine.dock_a.state(), Some(&child::State::Leaf));
    assert!(!machine.is_poisoned());
    assert!(machine.termination().is_none());

    // The completion event is consumed: the next event does not raise it again.
    let next = run(&mut machine, Input::A(ChildInput::Common));

    assert_eq!(next, ["leaf.event"]);
}

// sotu[verify error.completion]
#[test]
fn a_failing_completion_function_after_a_transition_of_the_child_keeps_the_entered_leaf() {
    let (mut machine, _) = init(failing_in(child::State::Side));

    run(&mut machine, Input::ToA);
    let (result, trace) = send(&mut machine, Input::A(ChildInput::Step));

    let Err(Failure::Completion { error }) = result else {
        panic!("{result:?}");
    };

    assert_eq!(error, Error::Child(child::Error::Completion));
    assert_eq!(
        trace,
        [
            "leaf.event",
            "leaf.exit",
            "child.step",
            "side.entry",
            "side.completion",
        ]
    );
    assert_eq!(machine.state(), Some(&State::DockA));
    assert_eq!(machine.dock_a.state(), Some(&child::State::Side));
    assert!(!machine.is_poisoned());
    assert!(machine.termination().is_none());

    let next = run(&mut machine, Input::A(ChildInput::Common));

    assert_eq!(next, ["side.event", "region.event"]);
}
