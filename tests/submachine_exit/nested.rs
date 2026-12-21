//! Tests of a transition to an exit point through two submachine states.
//!
//! `Outer` has a submachine state `Slot` whose child is `Top`. `Top` has a
//! submachine state `Dock` whose child has the exit points. The three machines
//! have three different error types.

use sotu::{Failure, Response, Termination};

use super::outer::{self, State};
use super::rig::{init, send};
use super::root::Root;
use super::top;
use crate::Log;
use crate::leaver::{self, Event};

/// The event that makes the grandchild leave through the exit point that the
/// middle machine continues through its own exit point `Out`.
const QUIT: Event = Event::Leave(leaver::Exit::Quit);

/// Returns a root machine that the function `configure` has set up.
fn root(configure: impl FnOnce(&mut Root)) -> Root {
    let mut root = Root::default();

    configure(&mut root);

    root
}

// sotu[verify submachine.continuation]
#[test]
fn an_exit_point_through_two_submachine_states_runs_the_exits_from_the_inside_to_the_outside() {
    let (mut machine, _) = init(Root::default());

    let (result, trace) = send(&mut machine, QUIT);

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    // The exits and effects run from the inside to the outside: the grandchild
    // exits, its effect runs, `Dock` and the rest of the composite states of
    // `Top` exit, and the effect of the continuation of `Dock` runs. `Slot` and
    // its composite state exit after that, and the effect of the continuation of
    // `Slot` runs last, before the entry.
    assert_eq!(
        trace,
        [
            "leaf.event",
            "leaf.exit",
            "room.exit",
            "hall.exit",
            "leaver.quit",
            "dock.exit",
            "frame.exit",
            "top.leave",
            "slot.exit",
            "shell.exit",
            "outer.landing",
            "harbor.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Harbor));
    assert_eq!(machine.top.state(), None);
    assert_eq!(machine.top.leaver.state(), None);
}

// uml[verify sm.pseudo.terminate-ends-machine]
// sotu[verify submachine.exit-terminate]
#[test]
fn a_middle_continuation_that_terminates_exits_the_grandchild_and_dock_and_no_outer_state() {
    let (mut machine, _) = init(Root::default());

    let (result, trace) = send(&mut machine, Event::Leave(leaver::Exit::Halt));

    assert!(matches!(result, Ok(Response::Terminated)), "{result:?}");
    // The middle machine ends in the terminate pseudostate after its child and
    // `Dock` exited. It does not leave through an exit point, so the outer
    // continuation maps nothing and `Slot` does not exit.
    assert_eq!(
        trace,
        [
            "leaf.event",
            "leaf.exit",
            "room.exit",
            "hall.exit",
            "leaver.halt",
            "dock.exit",
            "top.terminate",
        ]
    );
    assert_eq!(machine.state(), None);
    assert_eq!(machine.top.state(), None);
    assert_eq!(machine.top.leaver.state(), None);
    assert!(!machine.is_poisoned());
    assert!(matches!(
        machine.termination(),
        Some(Termination::Terminated)
    ));
}

// uml[verify sm.pseudo.terminate-ends-machine]
// sotu[verify submachine.exit-terminate]
#[test]
fn an_outer_continuation_that_terminates_exits_each_submachine_state_and_no_composite_state() {
    let (mut machine, _) = init(Root::default());

    let (result, trace) = send(&mut machine, Event::Leave(leaver::Exit::Sink));

    assert!(matches!(result, Ok(Response::Terminated)), "{result:?}");
    // The exits and effects run from the inside to the outside: the
    // grandchild, `Dock` with the composite state of the middle machine, and
    // `Slot`. The composite state `Shell` of the outer machine does not exit,
    // because the machine ends in the terminate pseudostate.
    assert_eq!(
        trace,
        [
            "leaf.event",
            "leaf.exit",
            "room.exit",
            "hall.exit",
            "leaver.sink",
            "dock.exit",
            "frame.exit",
            "top.sink",
            "slot.exit",
            "outer.terminate",
        ]
    );
    assert_eq!(machine.state(), None);
    assert_eq!(machine.top.state(), None);
    assert_eq!(machine.top.leaver.state(), None);
    assert!(!machine.is_poisoned());
    assert!(matches!(
        machine.termination(),
        Some(Termination::Terminated)
    ));
}

// sotu[verify submachine.exit-terminate]
#[test]
fn an_outer_continuation_that_terminates_after_a_choice_exits_the_submachine_state_only() {
    let mut root = Root::default();

    root.top.leaver.pick = leaver::Exit::Sink;

    let (mut machine, _) = init(root);

    let (result, trace) = send(&mut machine, Event::Branch);

    assert!(matches!(result, Ok(Response::Terminated)), "{result:?}");
    // The choice ended the transition of the grandchild in the middle of its
    // run, so the middle machine ran its whole transition, with its exit
    // behaviors, before the outer machine ended. The outer machine exits `Slot`
    // and runs its effect, and it exits no composite state.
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
            "top.sink",
            "slot.exit",
            "outer.terminate",
        ]
    );
    assert_eq!(machine.state(), None);
    assert_eq!(machine.top.state(), None);
    assert_eq!(machine.top.leaver.state(), None);
    assert!(matches!(
        machine.termination(),
        Some(Termination::Terminated)
    ));
}

#[test]
fn a_failing_choice_of_the_middle_machine_reports_its_error_in_the_error_type_of_the_outer_machine()
{
    let (error, trace) = failing_step(Event::Leave(leaver::Exit::Decide), |root| {
        root.top.decision = top::Decision::Fail
    });

    // The choice runs after the grandchild and `Dock` exited. The middle
    // machine has no recovery function, so the outer machine takes the failure
    // as its own.
    assert_eq!(error, outer::Error::Top(top::Error::Choice));
    assert_eq!(
        trace,
        [
            "leaf.event",
            "leaf.exit",
            "room.exit",
            "hall.exit",
            "leaver.decide",
            "dock.exit",
            "top.choice",
        ]
    );
}

#[test]
fn a_choice_that_returns_an_exit_point_runs_the_middle_machine_before_the_outer_machine() {
    let mut root = Root::default();

    root.top.leaver.pick = leaver::Exit::Quit;

    let (mut machine, _) = init(root);

    let (result, trace) = send(&mut machine, Event::Branch);

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    // The choice ends the transition of the grandchild in the middle of its
    // run, so the middle machine runs its transition at once. The outer machine
    // runs its part when the middle machine has left through its exit point.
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
            "slot.exit",
            "shell.exit",
            "outer.landing",
            "harbor.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Harbor));
}

/// Sends `event` to a root machine that `configure` set up, and returns the
/// error of the failed transition with the trace. No machine has a recovery
/// function, so the function checks that the root machine is poisoned.
fn failing_step(event: Event, configure: impl FnOnce(&mut Root)) -> (outer::Error, Log) {
    let (mut machine, _) = init(root(configure));

    let (result, trace) = send(&mut machine, event);

    let Err(Failure::Execution(failed)) = result else {
        panic!("{result:?}");
    };

    assert!(!failed.recovered);
    assert_eq!(machine.state(), None);
    assert!(machine.is_poisoned());

    (failed.error, trace)
}

#[test]
fn a_failing_exit_behavior_of_the_grandchild_fails_the_transition_of_the_outer_machine() {
    let (error, trace) = failing_step(QUIT, |root| root.top.leaver.fault = leaver::Fault::LeafExit);

    // The error of the grandchild has the error type of the outer machine, with
    // the error type of the middle machine on the way.
    assert_eq!(
        error,
        outer::Error::Top(top::Error::Leaver(leaver::Error::LeafExit))
    );
    assert_eq!(trace, ["leaf.event", "leaf.exit",]);
}

#[test]
fn a_failing_effect_of_the_grandchild_fails_the_transition_of_the_outer_machine() {
    let (error, trace) = failing_step(QUIT, |root| root.top.leaver.fault = leaver::Fault::Effect);

    assert_eq!(
        error,
        outer::Error::Top(top::Error::Leaver(leaver::Error::Effect))
    );
    assert_eq!(
        trace,
        [
            "leaf.event",
            "leaf.exit",
            "room.exit",
            "hall.exit",
            "leaver.quit",
        ]
    );
}

#[test]
fn a_failing_exit_behavior_of_the_middle_submachine_state_fails_the_outer_transition() {
    let (error, trace) = failing_step(QUIT, |root| root.top.fault = top::Fault::DockExit);

    assert_eq!(error, outer::Error::Top(top::Error::DockExit));
    assert_eq!(
        trace,
        [
            "leaf.event",
            "leaf.exit",
            "room.exit",
            "hall.exit",
            "leaver.quit",
            "dock.exit",
        ]
    );
}

#[test]
fn a_failing_effect_of_the_middle_machine_fails_the_transition_of_the_outer_machine() {
    let (error, trace) = failing_step(QUIT, |root| root.top.fault = top::Fault::Effect);

    assert_eq!(error, outer::Error::Top(top::Error::Effect));
    assert_eq!(
        trace,
        [
            "leaf.event",
            "leaf.exit",
            "room.exit",
            "hall.exit",
            "leaver.quit",
            "dock.exit",
            "frame.exit",
            "top.leave",
        ]
    );
}

#[test]
fn a_failing_exit_behavior_of_the_outer_submachine_state_fails_the_outer_transition() {
    let (error, trace) = failing_step(QUIT, |root| root.fault = outer::Fault::SlotExit);

    assert_eq!(error, outer::Error::SlotExit);
    assert_eq!(
        trace,
        [
            "leaf.event",
            "leaf.exit",
            "room.exit",
            "hall.exit",
            "leaver.quit",
            "dock.exit",
            "frame.exit",
            "top.leave",
            "slot.exit",
        ]
    );
}

#[test]
fn a_failing_effect_of_the_grandchild_after_a_choice_fails_the_transition_of_the_middle_machine() {
    let (error, trace) = failing_step(Event::Branch, |root| {
        root.top.leaver.fault = leaver::Fault::Effect
    });

    // The middle machine runs its transition at once after the choice. It has no
    // recovery function, so the outer machine takes the failure as its own.
    assert_eq!(
        error,
        outer::Error::Top(top::Error::Leaver(leaver::Error::Effect))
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
        ]
    );
}

#[test]
fn a_failing_behavior_of_the_grandchild_applies_the_recovery_function_of_the_outer_machine() {
    let (mut machine, _) = init(root(|root| {
        root.top.leaver.fault = leaver::Fault::LeafExit;
        root.recovers = true;
    }));

    let (result, trace) = send(&mut machine, QUIT);

    let Err(Failure::Execution(failed)) = result else {
        panic!("{result:?}");
    };

    assert_eq!(
        failed.error,
        outer::Error::Top(top::Error::Leaver(leaver::Error::LeafExit))
    );
    assert!(failed.recovered);
    assert_eq!(trace, ["leaf.event", "leaf.exit", "harbor.entry",]);
    assert_eq!(machine.state(), Some(&State::Harbor));
    assert!(!machine.is_poisoned());
}

#[test]
fn a_failing_behavior_of_the_grandchild_applies_the_recovery_function_of_the_middle_machine() {
    let (mut machine, _) = init(root(|root| {
        root.top.leaver.fault = leaver::Fault::LeafExit;
        root.top.recovers = true;
    }));

    let (result, trace) = send(&mut machine, Event::Go);

    let Err(Failure::Execution(failed)) = result else {
        panic!("{result:?}");
    };

    // The middle machine runs its own transition and recovers. The submachine
    // state of the outer machine stays active in the recovery target of the
    // middle machine.
    assert_eq!(
        failed.error,
        outer::Error::Top(top::Error::Leaver(leaver::Error::LeafExit))
    );
    assert!(failed.recovered);
    assert_eq!(trace, ["leaf.event", "leaf.exit", "landing.entry",]);
    assert_eq!(machine.state(), Some(&State::Slot));
    assert_eq!(machine.top.state(), Some(&top::State::Landing));
    assert!(!machine.is_poisoned());
}

#[test]
fn a_recovery_target_of_the_grandchild_that_is_an_exit_point_does_not_map_the_exit_point() {
    let (mut machine, _) = init(root(|root| {
        root.top.leaver.fault = leaver::Fault::LeafExit;
        root.top.leaver.recovers_to_exit_point = true;
        root.top.recovers = true;
    }));

    let (result, trace) = send(&mut machine, Event::Restart);

    let Err(Failure::Execution(failed)) = result else {
        panic!("{result:?}");
    };

    // The middle machine takes the failure as a failure of its own transition
    // and applies its recovery function. The submachine state of the outer
    // machine stays active in the recovery target of the middle machine.
    assert_eq!(
        failed.error,
        outer::Error::Top(top::Error::Leaver(leaver::Error::LeafExit))
    );
    assert!(failed.recovered);
    assert_eq!(
        trace,
        [
            "leaf.event",
            "leaf.exit",
            "leaver.recovered",
            "landing.entry"
        ]
    );
    assert_eq!(machine.state(), Some(&State::Slot));
    assert_eq!(machine.top.state(), Some(&top::State::Landing));
    assert!(!machine.is_poisoned());
}
