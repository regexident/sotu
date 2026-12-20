//! Tests of an exit point that a choice of the child returns.
//!
//! A choice of the child runs in the middle of the transition of the child. The
//! child finishes the transition, and the continuation of the parent maps the
//! exit point after that.

use sotu::{Failure, Termination};

use super::rig::{init, send};
use super::root::Root;
use super::top::{Error, Exit, State};
use crate::leaver::{self, Event};

/// Returns a root machine whose child leaves through `exit_point` after its
/// choice.
fn picking(exit_point: leaver::Exit) -> Root {
    let mut root = Root::default();

    root.leaver.pick = exit_point;

    root
}

// sotu[verify submachine.continuation]
#[test]
fn a_choice_that_returns_an_exit_point_runs_the_rest_of_the_transition_of_the_child_first() {
    let (mut machine, _) = init(Root::default());

    let (result, trace) = send(&mut machine, Event::Branch);

    assert!(
        matches!(result, Ok(sotu::Response::Transitioned)),
        "{result:?}"
    );
    // The leaf exits before the choice runs, and the child exits its composite
    // states after that. The parent runs its part when the child finished.
    assert_eq!(
        trace,
        [
            "leaf.event",
            "leaf.exit",
            "leaver.choice",
            "room.exit",
            "hall.exit",
            "leaver.picked",
            "dock.exit",
            "frame.exit",
            "top.landing",
            "landing.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Landing));
}

#[test]
fn a_continuation_that_goes_to_an_exit_point_of_the_parent_after_a_choice_ends_the_root_machine() {
    let (mut machine, _) = init(picking(leaver::Exit::Quit));

    let (result, trace) = send(&mut machine, Event::Branch);

    assert!(
        matches!(result, Ok(sotu::Response::Terminated)),
        "{result:?}"
    );
    assert_eq!(
        trace,
        [
            "leaf.event",
            "leaf.exit",
            "leaver.choice",
            "room.exit",
            "hall.exit",
            "leaver.picked",
            "dock.exit",
            "frame.exit",
            "top.leave",
        ]
    );
    assert!(matches!(
        machine.termination(),
        Some(Termination::Exited(Exit::Out))
    ));
}

// sotu[verify submachine.exit-terminate]
#[test]
fn a_continuation_that_terminates_after_a_choice_exits_the_child_and_the_submachine_state_only() {
    let (mut machine, _) = init(picking(leaver::Exit::Halt));

    let (result, trace) = send(&mut machine, Event::Branch);

    assert!(
        matches!(result, Ok(sotu::Response::Terminated)),
        "{result:?}"
    );
    // The leaf exited before the choice ran. The child exits its composite
    // states and then the submachine state exits, but the composite state
    // `Frame` of the parent stays as it is. The effect of the child runs before
    // the effect of the parent.
    assert_eq!(
        trace,
        [
            "leaf.event",
            "leaf.exit",
            "leaver.choice",
            "room.exit",
            "hall.exit",
            "leaver.picked",
            "dock.exit",
            "top.terminate",
        ]
    );
    assert_eq!(machine.state(), None);
    assert_eq!(machine.leaver.state(), None);
    assert!(!machine.is_poisoned());
    assert!(matches!(
        machine.termination(),
        Some(Termination::Terminated)
    ));
}

#[test]
fn a_choice_of_the_parent_that_fails_after_a_choice_of_the_child_fails_the_transition_of_the_parent()
 {
    let mut root = picking(leaver::Exit::Decide);

    root.decision = super::top::Decision::Fail;

    let (mut machine, _) = init(root);

    let (result, trace) = send(&mut machine, Event::Branch);

    let Err(Failure::Execution(failed)) = result else {
        panic!("{result:?}");
    };

    // The child ran a part of its transition before the failure, so the failure
    // is not a failure of the selection. The parent has no recovery function.
    assert_eq!(failed.error, Error::Choice);
    assert!(!failed.recovered);
    assert_eq!(
        trace,
        [
            "leaf.event",
            "leaf.exit",
            "leaver.choice",
            "room.exit",
            "hall.exit",
            "leaver.picked",
            "dock.exit",
            "top.choice",
        ]
    );
    assert_eq!(machine.state(), None);
    assert!(machine.is_poisoned());
}

#[test]
fn a_failing_effect_of_the_child_after_a_choice_fails_the_transition_of_the_parent() {
    let mut root = Root::default();

    root.leaver.fault = leaver::Fault::Effect;

    let (mut machine, _) = init(root);

    let (result, trace) = send(&mut machine, Event::Branch);

    let Err(Failure::Execution(failed)) = result else {
        panic!("{result:?}");
    };

    // The parent has no recovery function. The effect of the child is the last
    // behavior that runs.
    assert_eq!(failed.error, Error::Leaver(leaver::Error::Effect));
    assert!(!failed.recovered);
    assert_eq!(
        trace,
        [
            "leaf.event",
            "leaf.exit",
            "leaver.choice",
            "room.exit",
            "hall.exit",
            "leaver.picked",
        ]
    );
    assert_eq!(machine.state(), None);
    assert!(machine.is_poisoned());
}
