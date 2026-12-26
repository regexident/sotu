//! Tests of the targets of a continuation of a generated parent whose
//! submachine states are in a composite state, and of the failures of the parent
//! after the child left through an exit point.
//!
//! The scenarios run in each combination of modes, with the same steps and the
//! same expected traces.

use sotu::{Failure, Response, Termination};

use super::lid;
use super::rig::{init, run, send};
use super::wringer::{Error, Exit, Input, State, Wringer};
use crate::signal::{Close, Jam, Order};

// sotu[verify submachine.continuation]
#[test]
fn a_choice_in_the_composite_state_runs_before_the_composite_state_exits() {
    let (mut machine, _) = init(Wringer::default());

    let trace = run(&mut machine, Input::Order(Order::Fill));

    assert_eq!(
        trace,
        ["idle.event", "rinse", "cycle.entry", "rinsing.entry"]
    );

    let (result, trace) = send(&mut machine, Input::Close(Close));

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    // The choice runs after the lid and `Rinsing` exited. The effect that it
    // returned runs after the exit of `Cycle`.
    assert_eq!(
        trace,
        [
            "up.event",
            "up.exit",
            "lid.close",
            "rinsing.exit",
            "wringer.decide",
            "cycle.exit",
            "wringer.decided",
            "done.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Done));
    assert_eq!(machine.front.state(), None);
}

// sotu[verify submachine.continuation]
#[test]
fn a_choice_that_returns_the_submachine_state_keeps_the_composite_state_active() {
    let wringer = Wringer {
        revisit: true,
        ..Wringer::default()
    };
    let (mut machine, _) = init(wringer);

    run(&mut machine, Input::Order(Order::Fill));
    let (result, trace) = send(&mut machine, Input::Close(Close));

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    // The choice reads the data of the wringer. `Cycle` does not exit, and the
    // lid enters by default after the effect.
    assert_eq!(
        trace,
        [
            "up.event",
            "up.exit",
            "lid.close",
            "rinsing.exit",
            "wringer.decide",
            "wringer.decided",
            "rinsing.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Rinsing));
    assert_eq!(machine.front.state(), Some(&lid::State::Up));
}

#[test]
fn a_continuation_that_targets_its_submachine_state_exits_and_enters_the_child() {
    let (mut machine, _) = init(Wringer::default());

    run(&mut machine, Input::Order(Order::Fill));
    let (result, trace) = send(&mut machine, Input::Jam(Jam));

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    // The composite state of the submachine state stays active.
    assert_eq!(
        trace,
        [
            "up.event",
            "up.exit",
            "lid.jam",
            "rinsing.exit",
            "wringer.again",
            "rinsing.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Rinsing));
    assert_eq!(machine.front.state(), Some(&lid::State::Up));
}

// sotu[verify root.exit-point]
#[test]
fn a_continuation_that_goes_to_an_exit_point_of_the_parent_ends_the_root_machine() {
    let (mut machine, _) = init(Wringer::default());

    run(&mut machine, Input::Order(Order::Drain));
    let (result, trace) = send(&mut machine, Input::Jam(Jam));

    assert!(matches!(result, Ok(Response::Terminated)), "{result:?}");
    // The root machine runs each exit behavior before the effect of the
    // continuation.
    assert_eq!(
        trace,
        [
            "up.event",
            "up.exit",
            "lid.jam",
            "spinning.exit",
            "cycle.exit",
            "wringer.quit",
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
    let (mut machine, _) = init(Wringer::default());

    run(&mut machine, Input::Order(Order::Drain));
    let (result, trace) = send(&mut machine, Input::Close(Close));

    assert!(matches!(result, Ok(Response::Terminated)), "{result:?}");
    // `Cycle` does not exit, because the machine ends in the terminate
    // pseudostate. The effect of the continuation runs last.
    assert_eq!(
        trace,
        [
            "up.event",
            "up.exit",
            "lid.close",
            "spinning.exit",
            "wringer.halt",
        ]
    );
    assert_eq!(machine.state(), None);
    assert_eq!(machine.back.state(), None);
    assert!(!machine.is_poisoned());
    assert!(matches!(
        machine.termination(),
        Some(Termination::Terminated)
    ));
}

// MARK: Failures after the child left

#[test]
fn a_failing_exit_behavior_of_the_submachine_state_fails_the_transition_of_the_parent() {
    // The target of the continuation is the terminate pseudostate for `Close`
    // and an exit point of the wringer for `Jam`.
    for (event, effect) in [
        (Input::Close(Close), "lid.close"),
        (Input::Jam(Jam), "lid.jam"),
    ] {
        let (mut machine, _) = init(Wringer::default());

        run(&mut machine, Input::Order(Order::Drain));
        machine.fail_exit = true;
        let (result, trace) = send(&mut machine, event);

        let Err(Failure::Execution(failed)) = result else {
            panic!("{result:?}");
        };

        assert_eq!(failed.error, Error::Exit);
        assert!(!failed.recovered);
        // The effect of the continuation does not run.
        assert_eq!(trace, ["up.event", "up.exit", effect, "spinning.exit"]);
        assert_eq!(machine.state(), None);
        assert!(machine.is_poisoned());
        assert!(machine.termination().is_none());
        assert_eq!(machine.back.state(), None);
    }
}

#[test]
fn a_failing_effect_of_the_continuation_fails_the_transition_of_the_parent() {
    let (mut machine, _) = init(Wringer::default());

    run(&mut machine, Input::Order(Order::Drain));
    machine.fail_effect = true;
    let (result, trace) = send(&mut machine, Input::Jam(Jam));

    let Err(Failure::Execution(failed)) = result else {
        panic!("{result:?}");
    };

    // The lid finished its transition before the continuation ran, so the
    // failure is a failure of the transition of the wringer.
    assert_eq!(failed.error, Error::Effect);
    assert!(!failed.recovered);
    assert_eq!(
        trace,
        [
            "up.event",
            "up.exit",
            "lid.jam",
            "spinning.exit",
            "cycle.exit",
            "wringer.quit",
        ]
    );
    assert_eq!(machine.state(), None);
    assert!(machine.is_poisoned());
    assert!(machine.termination().is_none());
    assert_eq!(machine.back.state(), None);
}
