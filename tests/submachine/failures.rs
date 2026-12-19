//! Tests of the machine that recovers from a failing behavior in a submachine
//! state.
//!
//! The innermost machine that selected the failing transition recovers. A
//! failure while the parent enters or exits the child is a failure of the
//! parent, also if the child has a recovery function.

use sotu::{Failed, Failure, Response};

use super::child::{self, Input as ChildInput};
use super::parent::{Error, Input, Parent, State};
use super::{StateMachine, init, run, send};

/// Returns a machine whose `DockA` is active, with the child in `Leaf`.
fn in_dock_a(parent: Parent) -> StateMachine<Parent> {
    let (mut machine, _) = init(parent);

    run(&mut machine, Input::ToA);

    machine
}

/// Returns the failure that a step must have reported.
fn execution_failure(result: Result<Response<Parent>, Failure<Parent>>) -> Failed<Error> {
    match result {
        Err(Failure::Execution(failed)) => failed,
        other => panic!("{other:?}"),
    }
}

// MARK: Failure in a transition of the child

// sotu[verify error.submachine]
#[test]
fn a_child_with_a_recovery_function_recovers_from_a_failure_in_its_own_transition() {
    let mut parent = Parent::default();
    parent.dock_a.recoverable = true;
    parent.recoverable = true;
    let mut machine = in_dock_a(parent);

    let (result, trace) = send(&mut machine, Input::A(ChildInput::Break));

    let failed = execution_failure(result);

    assert_eq!(failed.error, Error::Child(child::Error::Effect));
    assert!(failed.recovered);
    // The submachine state stays active and the parent does not recover.
    assert_eq!(
        trace,
        [
            "leaf.event",
            "leaf.exit",
            "fail",
            "child.recovery",
            "idle.entry"
        ]
    );
    assert_eq!(machine.state(), Some(&State::DockA));
    assert_eq!(machine.dock_a.state(), Some(&child::State::Idle));
    assert_eq!(machine.seen, None);
}

// sotu[verify error.submachine]
#[test]
fn a_child_that_recovers_into_a_final_state_completes_the_submachine_state() {
    let mut parent = Parent::default();
    parent.dock_a.recoverable = true;
    parent.dock_a.recover_to_done = true;
    let mut machine = in_dock_a(parent);

    let (result, trace) = send(&mut machine, Input::A(ChildInput::Break));

    let failed = execution_failure(result);

    assert_eq!(failed.error, Error::Child(child::Error::Effect));
    assert!(failed.recovered);
    assert_eq!(
        trace,
        [
            "leaf.event",
            "leaf.exit",
            "fail",
            "child.recovery",
            "a.completion",
            "a.exit",
            "group.exit",
            "a.completed",
            "idle.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Idle));
}

// sotu[verify error.submachine]
#[test]
fn a_parent_recovers_from_a_failure_in_a_transition_of_a_child_without_recovery() {
    let parent = Parent {
        recoverable: true,
        ..Parent::default()
    };
    let mut machine = in_dock_a(parent);

    let (result, trace) = send(&mut machine, Input::A(ChildInput::Break));

    let failed = execution_failure(result);

    assert_eq!(failed.error, Error::Child(child::Error::Effect));
    assert!(failed.recovered);
    // The recovery drops the configuration and runs no exit behavior.
    assert_eq!(
        trace,
        [
            "leaf.event",
            "leaf.exit",
            "fail",
            "parent.recovery",
            "idle.entry"
        ]
    );
    assert_eq!(machine.seen, Some(Error::Child(child::Error::Effect)));
    assert_eq!(machine.state(), Some(&State::Idle));
    assert_eq!(machine.dock_a.state(), None);
}

#[test]
fn a_failure_in_a_transition_of_a_child_poisons_the_machine_if_no_machine_recovers() {
    let mut machine = in_dock_a(Parent::default());

    let (result, trace) = send(&mut machine, Input::A(ChildInput::Break));

    let failed = execution_failure(result);

    assert_eq!(failed.error, Error::Child(child::Error::Effect));
    assert!(!failed.recovered);
    assert_eq!(trace, ["leaf.event", "leaf.exit", "fail"]);
    assert_eq!(machine.state(), None);
    assert!(machine.is_poisoned());
    assert_eq!(machine.dock_a.state(), None);
}

// MARK: Failure in a transition of the parent

// sotu[verify error.submachine]
#[test]
fn a_failing_entry_of_the_child_is_a_failure_of_the_parent_that_enters_it() {
    let mut parent = Parent::default();
    parent.dock_a.recoverable = true;
    parent.dock_a.fail_entry = true;
    parent.recoverable = true;
    let (mut machine, _) = init(parent);

    let (result, trace) = send(&mut machine, Input::ToA);

    let failed = execution_failure(result);

    assert_eq!(failed.error, Error::Child(child::Error::Entry));
    assert!(failed.recovered);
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
            "parent.recovery",
            "idle.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Idle));
}

// sotu[verify error.submachine]
#[test]
fn a_failing_exit_of_the_child_is_a_failure_of_the_parent_that_exits_it() {
    let mut parent = Parent::default();
    parent.dock_a.recoverable = true;
    parent.dock_a.fail_exit = true;
    parent.recoverable = true;
    let mut machine = in_dock_a(parent);

    let (result, trace) = send(&mut machine, Input::Leave);

    let failed = execution_failure(result);

    assert_eq!(failed.error, Error::Child(child::Error::Exit));
    assert!(failed.recovered);
    assert_eq!(
        trace,
        [
            "a.event",
            "group.event",
            "leaf.exit",
            "parent.recovery",
            "idle.entry"
        ]
    );
    assert_eq!(machine.state(), Some(&State::Idle));
}
