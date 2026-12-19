//! Tests of each result that the entry of a child through an entry point can
//! have.

use sotu::{Failure, Response, Termination};

use super::middle::{self, Point};
use super::top::{Error, Input, State, Top};
use super::{init, run, send};
use crate::inner;

#[test]
fn an_entry_point_to_a_final_state_completes_the_submachine_state() {
    let (mut machine, _) = init(Top::default());

    let (result, trace) = send(&mut machine, Input::Via(Point::Finish));

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    // The final state has no entry behavior. The completion event of `Dock`
    // exits the child and `Dock`, and the completion transition continues.
    assert_eq!(
        trace,
        [
            "idle.event",
            "idle.exit",
            "top.incoming",
            "frame.entry",
            "dock.entry",
            "point.finish",
            "dock.completion",
            "dock.exit",
            "frame.exit",
            "top.completed",
            "idle.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Idle));
}

#[test]
fn an_entry_point_to_the_terminate_pseudostate_ends_the_root_machine() {
    let (mut machine, _) = init(Top::default());

    let (result, trace) = send(&mut machine, Input::Via(Point::Stop));

    assert!(matches!(result, Ok(Response::Terminated)), "{result:?}");
    // The effect of the entry point runs, and no exit behavior runs.
    assert_eq!(
        trace,
        [
            "idle.event",
            "idle.exit",
            "top.incoming",
            "frame.entry",
            "dock.entry",
            "point.stop",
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
fn a_failing_effect_of_an_entry_point_fails_the_transition_and_the_parent_recovers() {
    let mut top = Top::default();
    top.middle.recoverable = true;
    top.recoverable = true;
    let (mut machine, _) = init(top);

    let (result, trace) = send(&mut machine, Input::Via(Point::Fail));

    let Err(Failure::Execution(failed)) = result else {
        panic!("{result:?}");
    };

    // The failure occurs while the parent enters the child, so the parent
    // recovers, also if the child has a recovery function.
    assert_eq!(failed.error, Error::Middle(middle::Error::Effect));
    assert!(failed.recovered);
    assert_eq!(
        trace,
        [
            "idle.event",
            "idle.exit",
            "top.incoming",
            "frame.entry",
            "dock.entry",
            "point.fail",
            "top.recovery",
            "idle.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Idle));
    assert!(!machine.is_poisoned());
}

#[test]
fn a_failing_effect_of_an_entry_point_poisons_a_parent_without_a_recovery_function() {
    let (mut machine, _) = init(Top::default());

    let (result, trace) = send(&mut machine, Input::Via(Point::Fail));

    let Err(Failure::Execution(failed)) = result else {
        panic!("{result:?}");
    };

    assert_eq!(failed.error, Error::Middle(middle::Error::Effect));
    assert!(!failed.recovered);
    assert_eq!(
        trace,
        [
            "idle.event",
            "idle.exit",
            "top.incoming",
            "frame.entry",
            "dock.entry",
            "point.fail",
        ]
    );
    assert_eq!(machine.state(), None);
    assert!(machine.is_poisoned());
}

#[test]
fn a_failing_effect_of_the_entry_point_of_a_grandchild_reports_the_error_of_each_level() {
    let mut top = Top::default();
    top.middle.recoverable = true;
    top.recoverable = true;
    let (mut machine, _) = init(top);

    let (result, trace) = send(&mut machine, Input::Via(Point::InnerBroken));

    let Err(Failure::Execution(failed)) = result else {
        panic!("{result:?}");
    };

    // Each level wraps the error of the level below with its own error type.
    // The parent recovers, because the failure occurs while it enters `Dock`.
    assert_eq!(
        failed.error,
        Error::Middle(middle::Error::Inner(inner::Error::Effect))
    );
    assert!(failed.recovered);
    assert_eq!(
        trace,
        [
            "idle.event",
            "idle.exit",
            "top.incoming",
            "frame.entry",
            "dock.entry",
            "point.inner_broken",
            "slot.entry",
            "inner.broken",
            "top.recovery",
            "idle.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Idle));
}

#[test]
fn a_failing_completion_function_of_the_child_keeps_the_leaf_of_an_entry_point() {
    let mut top = Top::default();
    top.middle.fail_completion = true;
    let (mut machine, _) = init(top);

    let (result, trace) = send(&mut machine, Input::Via(Point::Core));

    let Err(Failure::Completion { error }) = result else {
        panic!("{result:?}");
    };

    assert_eq!(error, Error::Middle(middle::Error::Completion));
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
            "core.completion",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Dock));
    assert_eq!(machine.middle.state(), Some(&middle::State::Core));
    assert!(!machine.is_poisoned());

    // The completion event is consumed, so the next step leaves the child
    // without a second completion.
    let next = run(&mut machine, Input::Leave);

    assert_eq!(
        next,
        [
            "core.exit",
            "shell.exit",
            "dock.exit",
            "frame.exit",
            "top.leave",
            "idle.entry",
        ]
    );
}
