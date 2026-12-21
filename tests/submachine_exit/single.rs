//! Tests of a transition of a child to an exit point, and of the continuation
//! of the parent that maps the exit point to a target.

use sotu::{Failure, Response, Termination};

use super::rig::{init, send};
use super::root::Root;
use super::top::{self, Decision, Exit, State};
use crate::Log;
use crate::leaver::{self, Event};

/// Returns a root machine that the function `configure` has set up.
fn root(configure: impl FnOnce(&mut Root)) -> Root {
    let mut root = Root::default();

    configure(&mut root);

    root
}

/// Asserts that the root machine is in its submachine state while the child is
/// in its leaf. The arguments are the leaves of the two machines.
fn assert_docked(state: Option<&State>, child: Option<&leaver::State>) {
    assert_eq!(state, Some(&State::Dock));
    assert_eq!(child, Some(&leaver::State::Leaf));
}

// uml[verify sm.sub.exit-point-kind]
// uml[verify sm.sub.exit-point-inverse]
// uml[verify sm.sub.exit-reference-source]
// uml[verify sm.entry.exit-point-exit-behavior]
// uml[verify sm.entry.exit-point-behavior-sequence]
// sotu[verify submachine.continuation]
#[test]
fn a_transition_to_an_exit_point_exits_the_child_before_the_submachine_state() {
    let (mut machine, _) = init(Root::default());

    let (result, trace) = send(&mut machine, Event::Go);

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    // The handler of the leaf selects the transition. The child exits innermost
    // first, then the effect of the child runs, and then the submachine state
    // and the composite state of the parent exit. The effect of the
    // continuation runs after all exits, before the entry of the target.
    assert_eq!(
        trace,
        [
            "leaf.event",
            "leaf.exit",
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

// uml[verify sm.sub.exit-point-inverse]
// uml[verify sm.sub.exit-reference-source]
// sotu[verify submachine.continuation]
#[test]
fn the_continuation_maps_each_exit_point_of_the_child_to_its_own_target() {
    let (mut machine, _) = init(Root::default());

    let (result, trace) = send(&mut machine, Event::Abort);

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    // The exit point `Done` maps to the effect `top.landing` in the test above,
    // and the exit point `Abort` maps to the effect `top.aborted` here. The
    // target is the same state.
    assert_eq!(
        trace,
        [
            "leaf.event",
            "leaf.exit",
            "room.exit",
            "hall.exit",
            "leaver.abort",
            "dock.exit",
            "frame.exit",
            "top.aborted",
            "landing.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Landing));
    assert_eq!(machine.leaver.state(), None);
}

// sotu[verify submachine.continuation]
#[test]
fn a_continuation_that_targets_a_choice_runs_the_choice_after_the_child_exited() {
    let (mut machine, _) = init(Root::default());

    let (result, trace) = send(&mut machine, Event::Leave(leaver::Exit::Decide));

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    // The choice is in `Frame`. It runs after the child and the submachine state
    // exited, and before `Frame` exits. The effect that the choice returned runs
    // after the exit of `Frame`.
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
            "frame.exit",
            "top.decided",
            "landing.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Landing));
    assert_eq!(machine.leaver.state(), None);
}

// sotu[verify submachine.continuation]
#[test]
fn a_choice_of_the_parent_decides_the_target_from_the_data_of_the_parent() {
    let (mut machine, _) = init(root(|root| root.decision = Decision::Revisit));

    let (result, trace) = send(&mut machine, Event::Leave(leaver::Exit::Decide));

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    // The choice returns the submachine state, so `Frame` stays active. The
    // submachine state and the child enter by default after the effect.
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
            "top.decided",
            "dock.entry",
            "hall.entry",
            "room.entry",
            "leaf.entry",
        ]
    );
    assert_docked(machine.state(), machine.leaver.state());
}

#[test]
fn a_choice_of_the_parent_that_fails_fails_the_transition_after_the_child_exited() {
    let (mut machine, _) = init(root(|root| root.decision = Decision::Fail));

    let (result, trace) = send(&mut machine, Event::Leave(leaver::Exit::Decide));

    let Err(Failure::Execution(failed)) = result else {
        panic!("{result:?}");
    };

    // The child ran its whole transition before the choice. The parent has no
    // recovery function, so it has no configuration afterwards.
    assert_eq!(failed.error, top::Error::Choice);
    assert!(!failed.recovered);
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
    assert_eq!(machine.state(), None);
    assert_eq!(machine.leaver.state(), None);
    assert!(machine.is_poisoned());
}

#[test]
fn a_continuation_that_targets_the_submachine_state_exits_and_enters_the_child() {
    let (mut machine, _) = init(Root::default());

    let (result, trace) = send(&mut machine, Event::Leave(leaver::Exit::Again));

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    // The composite state of the submachine state stays active. The child
    // exits, the effect of the child runs, and the submachine state exits. After
    // the effect of the continuation, the submachine state and the child enter
    // by default.
    assert_eq!(
        trace,
        [
            "leaf.event",
            "leaf.exit",
            "room.exit",
            "hall.exit",
            "leaver.again",
            "dock.exit",
            "top.revisit",
            "dock.entry",
            "hall.entry",
            "room.entry",
            "leaf.entry",
        ]
    );
    assert_docked(machine.state(), machine.leaver.state());
}

// sotu[verify root.exit-point]
#[test]
fn a_continuation_that_goes_to_an_exit_point_of_the_parent_ends_the_root_machine() {
    let (mut machine, _) = init(Root::default());

    let (result, trace) = send(&mut machine, Event::Leave(leaver::Exit::Quit));

    // The root machine ran every exit behavior before the effect of the
    // continuation.
    assert!(matches!(result, Ok(Response::Terminated)), "{result:?}");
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
    assert_eq!(machine.state(), None);
    assert!(!machine.is_poisoned());
    assert!(matches!(
        machine.termination(),
        Some(Termination::Exited(Exit::Out))
    ));
}

// uml[verify sm.pseudo.terminate-ends-machine]
// sotu[verify submachine.exit-terminate]
#[test]
fn a_continuation_that_terminates_exits_the_child_and_the_submachine_state_and_no_further_state() {
    let (mut machine, _) = init(Root::default());

    let (result, trace) = send(&mut machine, Event::Leave(leaver::Exit::Halt));

    assert!(matches!(result, Ok(Response::Terminated)), "{result:?}");
    // The child exits and its effect runs, and then the submachine state exits.
    // The composite state `Frame` does not exit, because the machine ends in the
    // terminate pseudostate. The effect of the continuation runs last.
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
    assert_eq!(machine.leaver.state(), None);
    assert_eq!(machine.state(), None);
    assert!(!machine.is_poisoned());
    assert!(matches!(
        machine.termination(),
        Some(Termination::Terminated)
    ));
}

/// Sends `Event::Go` to a root machine that `configure` set up, and returns the
/// error of the failed transition with the trace. The root machine has no
/// recovery function, so the function checks that it is poisoned.
fn failing_step(configure: impl FnOnce(&mut Root)) -> (top::Error, Log) {
    let (mut machine, _) = init(root(configure));

    let (result, trace) = send(&mut machine, Event::Go);

    let Err(Failure::Execution(failed)) = result else {
        panic!("{result:?}");
    };

    assert!(!failed.recovered);
    assert_eq!(machine.state(), None);
    assert_eq!(machine.leaver.state(), None);
    assert!(machine.is_poisoned());

    (failed.error, trace)
}

#[test]
fn a_failing_exit_behavior_of_the_child_fails_the_transition_of_the_parent() {
    let (error, trace) = failing_step(|root| root.leaver.fault = leaver::Fault::LeafExit);

    // The error of the child has the error type of the parent. Nothing runs
    // after the exit behavior that failed.
    assert_eq!(error, top::Error::Leaver(leaver::Error::LeafExit));
    assert_eq!(trace, ["leaf.event", "leaf.exit"]);
}

#[test]
fn a_failing_effect_of_the_child_fails_the_transition_of_the_parent() {
    let (error, trace) = failing_step(|root| root.leaver.fault = leaver::Fault::Effect);

    assert_eq!(error, top::Error::Leaver(leaver::Error::Effect));
    assert_eq!(
        trace,
        [
            "leaf.event",
            "leaf.exit",
            "room.exit",
            "hall.exit",
            "leaver.go",
        ]
    );
}

#[test]
fn a_failing_exit_behavior_of_the_submachine_state_fails_the_transition_of_the_parent() {
    let (error, trace) = failing_step(|root| root.fault = top::Fault::DockExit);

    assert_eq!(error, top::Error::DockExit);
    assert_eq!(
        trace,
        [
            "leaf.event",
            "leaf.exit",
            "room.exit",
            "hall.exit",
            "leaver.go",
            "dock.exit",
        ]
    );
}

#[test]
fn a_failing_exit_behavior_of_the_submachine_state_before_a_terminate_target_fails_the_transition()
{
    let (mut machine, _) = init(root(|root| root.fault = top::Fault::DockExit));

    let (result, trace) = send(&mut machine, Event::Leave(leaver::Exit::Halt));

    let Err(Failure::Execution(failed)) = result else {
        panic!("{result:?}");
    };

    // The effect of the continuation does not run, and the machine does not
    // end in the terminate pseudostate.
    assert_eq!(failed.error, top::Error::DockExit);
    assert!(!failed.recovered);
    assert_eq!(
        trace,
        [
            "leaf.event",
            "leaf.exit",
            "room.exit",
            "hall.exit",
            "leaver.halt",
            "dock.exit",
        ]
    );
    assert_eq!(machine.state(), None);
    assert_eq!(machine.leaver.state(), None);
    assert!(machine.is_poisoned());
    assert!(machine.termination().is_none());
}

#[test]
fn a_failing_behavior_of_the_child_applies_the_recovery_function_of_the_parent() {
    let (mut machine, _) = init(root(|root| {
        root.leaver.fault = leaver::Fault::LeafExit;
        root.recovers = true;
    }));

    let (result, trace) = send(&mut machine, Event::Go);

    let Err(Failure::Execution(failed)) = result else {
        panic!("{result:?}");
    };

    // The recovery runs no exit behavior. It enters the target of the recovery
    // function of the parent.
    assert_eq!(failed.error, top::Error::Leaver(leaver::Error::LeafExit));
    assert!(failed.recovered);
    assert_eq!(trace, ["leaf.event", "leaf.exit", "landing.entry",]);
    assert_eq!(machine.state(), Some(&State::Landing));
    assert!(!machine.is_poisoned());
}

#[test]
fn a_recovery_target_of_the_child_that_is_an_exit_point_does_not_map_the_exit_point() {
    let (mut machine, _) = init(root(|root| {
        root.leaver.fault = leaver::Fault::LeafExit;
        root.leaver.recovers_to_exit_point = true;
        root.recovers = true;
    }));

    let (result, trace) = send(&mut machine, Event::Restart);

    let Err(Failure::Execution(failed)) = result else {
        panic!("{result:?}");
    };

    // The child cannot recover, because the parent does not map the exit point
    // of a recovery. The parent takes the failure as a failure of its own
    // transition, and it applies its recovery function.
    assert_eq!(failed.error, top::Error::Leaver(leaver::Error::LeafExit));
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
    assert_eq!(machine.state(), Some(&State::Landing));
    assert!(!machine.is_poisoned());
}

#[test]
fn a_failing_effect_of_the_continuation_fails_the_transition_of_the_parent() {
    let (error, trace) = failing_step(|root| root.fault = top::Fault::Effect);

    // The child finished its transition before the continuation ran, so the
    // failure is a failure of the transition of the parent.
    assert_eq!(error, top::Error::Effect);
    assert_eq!(
        trace,
        [
            "leaf.event",
            "leaf.exit",
            "room.exit",
            "hall.exit",
            "leaver.go",
            "dock.exit",
            "frame.exit",
            "top.landing",
        ]
    );
}

// sotu[verify error.submachine]
#[test]
fn a_failing_exit_behavior_of_the_child_recovers_inside_the_submachine_state() {
    let (mut machine, _) = init(root(|root| {
        root.leaver.fault = leaver::Fault::LeafExit;
        root.leaver.recovers_inside = true;
    }));

    let (result, trace) = send(&mut machine, Event::Go);

    let Err(Failure::Execution(failed)) = result else {
        panic!("{result:?}");
    };

    // The exit of the child is a part of a transition that the child selected,
    // so the child recovers. The recovery enters its initial state again. The
    // effect of the transition and the continuation do not run.
    assert_eq!(failed.error, top::Error::Leaver(leaver::Error::LeafExit));
    assert!(failed.recovered);
    assert_eq!(
        trace,
        [
            "leaf.event",
            "leaf.exit",
            "hall.entry",
            "room.entry",
            "leaf.entry",
        ]
    );
    assert_docked(machine.state(), machine.leaver.state());
    assert!(!machine.is_poisoned());
}

// sotu[verify error.submachine]
#[test]
fn a_failing_effect_of_the_child_recovers_inside_the_submachine_state() {
    let (mut machine, _) = init(root(|root| {
        root.leaver.fault = leaver::Fault::Effect;
        root.leaver.recovers_inside = true;
    }));

    let (result, trace) = send(&mut machine, Event::Go);

    let Err(Failure::Execution(failed)) = result else {
        panic!("{result:?}");
    };

    // The child exited before its effect failed. The recovery enters the child
    // again, and the submachine state stays active without an exit behavior.
    assert_eq!(failed.error, top::Error::Leaver(leaver::Error::Effect));
    assert!(failed.recovered);
    assert_eq!(
        trace,
        [
            "leaf.event",
            "leaf.exit",
            "room.exit",
            "hall.exit",
            "leaver.go",
            "hall.entry",
            "room.entry",
            "leaf.entry",
        ]
    );
    assert_docked(machine.state(), machine.leaver.state());
    assert!(!machine.is_poisoned());
}

// sotu[verify error.submachine]
#[test]
fn a_child_that_recovers_inside_the_submachine_state_handles_the_next_event() {
    let (mut machine, _) = init(root(|root| {
        root.leaver.fault = leaver::Fault::LeafExit;
        root.leaver.recovers_inside = true;
    }));

    let (result, _) = send(&mut machine, Event::Go);

    assert!(matches!(result, Err(Failure::Execution(_))), "{result:?}");

    machine.leaver.fault = leaver::Fault::None;

    let (result, trace) = send(&mut machine, Event::Go);

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    assert_eq!(
        trace,
        [
            "leaf.event",
            "leaf.exit",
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

#[test]
fn a_failing_effect_of_the_child_applies_the_recovery_function_of_the_parent() {
    let (mut machine, _) = init(root(|root| {
        root.leaver.fault = leaver::Fault::Effect;
        root.recovers = true;
    }));

    let (result, trace) = send(&mut machine, Event::Go);

    let Err(Failure::Execution(failed)) = result else {
        panic!("{result:?}");
    };

    // The child has no recovery function, so it has no state afterwards, and
    // the parent recovers into its own target.
    assert_eq!(failed.error, top::Error::Leaver(leaver::Error::Effect));
    assert!(failed.recovered);
    assert_eq!(
        trace,
        [
            "leaf.event",
            "leaf.exit",
            "room.exit",
            "hall.exit",
            "leaver.go",
            "landing.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Landing));
    assert_eq!(machine.leaver.state(), None);
    assert!(!machine.is_poisoned());
}
