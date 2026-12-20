//! Tests of a completion transition of the child that goes to an exit point.
//!
//! The child moves to a state whose completion function answers an exit point,
//! or a choice that returns one. The child finishes the transition, and the
//! continuation of the parent maps the exit point after that.

use sotu::{Failure, Response, Termination};

use super::rig::{init, send};
use super::root::Root;
use super::top::{self, State};
use crate::leaver::{self, Event};

/// Returns a root machine that the function `configure` has set up.
fn root(configure: impl FnOnce(&mut Root)) -> Root {
    let mut root = Root::default();

    configure(&mut root);

    root
}

// sotu[verify submachine.continuation]
#[test]
fn a_completion_function_that_answers_an_exit_point_exits_the_child_before_the_submachine_state() {
    let (mut machine, _) = init(Root::default());

    let (result, trace) = send(&mut machine, Event::Relay);

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    // The handler of the leaf moves the child to `Relay`. The completion event
    // of `Relay` is raised before the step ends, and its function answers the
    // exit point. The child exits innermost first and runs the effect, and then
    // the parent exits the submachine state and its composite state.
    assert_eq!(
        trace,
        [
            "leaf.event",
            "leaf.exit",
            "relay.entry",
            "relay.completion",
            "relay.exit",
            "room.exit",
            "hall.exit",
            "leaver.go",
            "dock.exit",
            "frame.exit",
            "top.landing",
            "landing.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Landing));
    assert_eq!(machine.leaver.state(), None);
}

// sotu[verify submachine.continuation]
#[test]
fn a_completion_function_that_answers_a_choice_with_an_exit_point_runs_the_rest_of_the_transition_of_the_child_first()
 {
    let (mut machine, _) = init(Root::default());

    let (result, trace) = send(&mut machine, Event::Switch);

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    // The completion transition of `Switch` leaves the state and runs the choice
    // in `Room`. The choice returns the exit point, so the child exits its
    // composite states after the choice and then runs the effect. The parent
    // runs its part when the child finished.
    assert_eq!(
        trace,
        [
            "leaf.event",
            "leaf.exit",
            "switch.entry",
            "switch.completion",
            "switch.exit",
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
    assert_eq!(machine.leaver.state(), None);
}

// uml[verify sm.pseudo.terminate-ends-machine]
// sotu[verify submachine.exit-terminate]
#[test]
fn a_continuation_that_terminates_after_a_completion_exits_the_child_and_the_submachine_state_only()
{
    let (mut machine, _) = init(root(|root| root.leaver.relay = leaver::Exit::Halt));

    let (result, trace) = send(&mut machine, Event::Relay);

    assert!(matches!(result, Ok(Response::Terminated)), "{result:?}");
    // The child exits and runs its effect, and then the submachine state exits.
    // The composite state `Frame` does not exit, because the machine ends in
    // the terminate pseudostate.
    assert_eq!(
        trace,
        [
            "leaf.event",
            "leaf.exit",
            "relay.entry",
            "relay.completion",
            "relay.exit",
            "room.exit",
            "hall.exit",
            "leaver.halt",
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

// sotu[verify submachine.continuation]
#[test]
fn a_continuation_that_goes_to_an_exit_point_of_the_parent_after_a_completion_ends_the_root_machine()
 {
    let (mut machine, _) = init(root(|root| root.leaver.relay = leaver::Exit::Quit));

    let (result, trace) = send(&mut machine, Event::Relay);

    assert!(matches!(result, Ok(Response::Terminated)), "{result:?}");
    assert_eq!(
        trace,
        [
            "leaf.event",
            "leaf.exit",
            "relay.entry",
            "relay.completion",
            "relay.exit",
            "room.exit",
            "hall.exit",
            "leaver.quit",
            "dock.exit",
            "frame.exit",
            "top.leave",
        ]
    );
    assert_eq!(machine.state(), None);
    assert_eq!(machine.leaver.state(), None);
    assert!(!machine.is_poisoned());
    assert!(matches!(
        machine.termination(),
        Some(Termination::Exited(top::Exit::Out))
    ));
}

// sotu[verify error.submachine]
#[test]
fn a_failing_effect_of_the_child_in_a_completion_fails_the_transition_of_the_parent() {
    let (mut machine, _) = init(root(|root| root.leaver.fault = leaver::Fault::Effect));

    let (result, trace) = send(&mut machine, Event::Relay);

    let Err(Failure::Execution(failed)) = result else {
        panic!("{result:?}");
    };

    // The child has no recovery function, so it has no configuration. The
    // failure is a failure of the transition of the parent, which has no
    // recovery function either.
    assert_eq!(failed.error, top::Error::Leaver(leaver::Error::Effect));
    assert!(!failed.recovered);
    assert_eq!(
        trace,
        [
            "leaf.event",
            "leaf.exit",
            "relay.entry",
            "relay.completion",
            "relay.exit",
            "room.exit",
            "hall.exit",
            "leaver.go",
        ]
    );
    assert_eq!(machine.state(), None);
    assert_eq!(machine.leaver.state(), None);
    assert!(machine.is_poisoned());
}

// sotu[verify error.submachine]
#[test]
fn a_failing_effect_of_the_child_in_a_completion_recovers_inside_the_submachine_state() {
    let (mut machine, _) = init(root(|root| {
        root.leaver.fault = leaver::Fault::Effect;
        root.leaver.recovers_inside = true;
    }));

    let (result, trace) = send(&mut machine, Event::Relay);

    let Err(Failure::Execution(failed)) = result else {
        panic!("{result:?}");
    };

    // The child exited before its effect failed. The recovery enters the child
    // again, the submachine state stays active without an exit behavior, and
    // the continuation does not run.
    assert_eq!(failed.error, top::Error::Leaver(leaver::Error::Effect));
    assert!(failed.recovered);
    assert_eq!(
        trace,
        [
            "leaf.event",
            "leaf.exit",
            "relay.entry",
            "relay.completion",
            "relay.exit",
            "room.exit",
            "hall.exit",
            "leaver.go",
            "hall.entry",
            "room.entry",
            "leaf.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Dock));
    assert_eq!(machine.leaver.state(), Some(&leaver::State::Leaf));
    assert!(!machine.is_poisoned());
}
