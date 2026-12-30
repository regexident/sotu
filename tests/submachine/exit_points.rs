//! Tests of a generated parent that continues after a generated child leaves
//! through an exit point, and of the failures of the parent after that.
//!
//! The scenarios run in each combination of modes, with the same steps and the
//! same expected traces.

use sotu::{Failure, Response, Termination};

use super::connection_points::lid;
use super::connection_points::washer::{Error, Input, State, Washer};
use super::connection_points::wringer;
use super::rig::{init, run, send};
use crate::signal::{Close, Jam, Latch, Order, Sort};

// sotu[verify submachine.continuation]
#[test]
fn a_choice_that_fails_after_the_lid_exited_fails_the_transition_of_the_washer() {
    let (mut machine, _) = init(Washer::default());

    run(&mut machine, Input::Order(Order::Drain));
    let (result, trace) = send(&mut machine, Input::Close(Close));

    let Err(Failure::Execution(failed)) = result else {
        panic!("{result:?}");
    };

    // The lid exited and ran its effect before the choice. The failure is a
    // failure of the transition of the washer, which has no recovery function.
    assert_eq!(failed.error, Error::Overflow);
    assert!(!failed.recovered);
    assert_eq!(
        trace,
        ["up.event", "up.exit", "lid.close", "checked.refused"]
    );
    assert!(machine.is_poisoned());
    assert_eq!(machine.back.state(), None);
}

// sotu[verify submachine.continuation]
#[test]
fn a_lid_whose_completion_function_answers_an_exit_point_leaves_through_it() {
    let (mut machine, _) = init(Washer::default());

    run(&mut machine, Input::Order(Order::Fill));
    let (result, trace) = send(&mut machine, Input::Latch(Latch));

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    // The handler of the lid moves it to `Latched`. The completion function of
    // `Latched` answers the exit point in the same step, so the lid exits and
    // runs its effect before the submachine state exits.
    assert_eq!(
        trace,
        [
            "up.event",
            "up.exit",
            "latched.entry",
            "latched.completion",
            "latched.exit",
            "lid.latch",
            "filling.exit",
            "washer.start",
            "washing.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Washing));
    assert_eq!(machine.front.state(), None);
}

// sotu[verify submachine.continuation]
#[test]
fn a_lid_whose_completion_function_answers_a_choice_with_an_exit_point_leaves_through_it() {
    let (mut machine, _) = init(Washer::default());

    run(&mut machine, Input::Order(Order::Fill));
    let (result, trace) = send(&mut machine, Input::Sort(Sort));

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    // The completion transition of `Sorting` leaves the state and runs the
    // choice, which returns the exit point `Jammed`. The lid runs its effect
    // before the submachine state exits.
    assert_eq!(
        trace,
        [
            "up.event",
            "up.exit",
            "sorting.entry",
            "sorting.completion",
            "sorting.exit",
            "lid.sorted",
            "lid.sort",
            "filling.exit",
            "washer.jam",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Idle));
    assert_eq!(machine.front.state(), None);
}

// sotu[verify error.submachine+1]
#[test]
fn a_failure_of_the_lid_in_its_transition_to_an_exit_point_runs_no_continuation() {
    // A handler, a completion function and a choice select the transition to the
    // exit point. In the last case the exit behavior fails, and in each other
    // case the effect fails.
    let handled = ["up.event", "up.exit", "lid.close"];
    let completed = [
        "up.event",
        "up.exit",
        "latched.entry",
        "latched.completion",
        "latched.exit",
        "lid.latch",
    ];
    let chosen = [
        "up.event",
        "up.exit",
        "sorting.entry",
        "sorting.completion",
        "sorting.exit",
        "lid.sorted",
        "lid.sort",
    ];
    let exited = ["up.event", "up.exit"];

    for (event, fail_exit, expected) in [
        (Input::Close(Close), false, &handled[..]),
        (Input::Latch(Latch), false, &completed[..]),
        (Input::Sort(Sort), false, &chosen[..]),
        (Input::Close(Close), true, &exited[..]),
    ] {
        let mut washer = Washer::default();
        washer.front.fail_exit = fail_exit;
        washer.front.fail_effect = !fail_exit;
        let (mut machine, _) = init(washer);

        run(&mut machine, Input::Order(Order::Fill));
        let (result, trace) = send(&mut machine, event);

        let Err(Failure::Execution(failed)) = result else {
            panic!("{result:?}");
        };

        // The washer has no recovery function, and neither has the lid.
        assert_eq!(failed.error, Error::Lid(lid::Fault));
        assert!(!failed.recovered);
        assert_eq!(trace, expected);
        assert_eq!(machine.state(), None);
        assert!(machine.is_poisoned());
        assert_eq!(machine.front.state(), None);
    }
}

#[test]
fn a_failing_exit_behavior_of_the_submachine_state_before_a_state_target_fails_the_transition() {
    let washer = Washer {
        fail_exit: true,
        ..Washer::default()
    };
    let (mut machine, _) = init(washer);

    run(&mut machine, Input::Order(Order::Fill));
    let (result, trace) = send(&mut machine, Input::Close(Close));

    let Err(Failure::Execution(failed)) = result else {
        panic!("{result:?}");
    };

    // The exit point `Closed` maps to the state `Washing`. Neither the effect of
    // the continuation nor the entry of `Washing` runs.
    assert_eq!(failed.error, Error::Exit);
    assert!(!failed.recovered);
    assert_eq!(trace, ["up.event", "up.exit", "lid.close", "filling.exit"]);
    assert_eq!(machine.state(), None);
    assert!(machine.is_poisoned());
    assert_eq!(machine.front.state(), None);
}

// sotu[verify submachine.continuation]
#[test]
fn a_choice_in_the_composite_state_runs_before_the_composite_state_exits() {
    let (mut machine, _) = init(wringer::Wringer::default());

    let trace = run(&mut machine, wringer::Input::Order(Order::Fill));

    assert_eq!(
        trace,
        ["idle.event", "rinse", "cycle.entry", "rinsing.entry"]
    );

    let (result, trace) = send(&mut machine, wringer::Input::Close(Close));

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
    assert_eq!(machine.state(), Some(&wringer::State::Done));
    assert_eq!(machine.front.state(), None);
}

// sotu[verify submachine.continuation]
#[test]
fn a_choice_that_returns_the_submachine_state_keeps_the_composite_state_active() {
    let wringer = wringer::Wringer {
        revisit: true,
        ..wringer::Wringer::default()
    };
    let (mut machine, _) = init(wringer);

    run(&mut machine, wringer::Input::Order(Order::Fill));
    let (result, trace) = send(&mut machine, wringer::Input::Close(Close));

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
    assert_eq!(machine.state(), Some(&wringer::State::Rinsing));
    assert_eq!(machine.front.state(), Some(&lid::State::Up));
}

#[test]
fn a_continuation_that_targets_its_submachine_state_exits_and_enters_the_child() {
    let (mut machine, _) = init(wringer::Wringer::default());

    run(&mut machine, wringer::Input::Order(Order::Fill));
    let (result, trace) = send(&mut machine, wringer::Input::Jam(Jam));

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
    assert_eq!(machine.state(), Some(&wringer::State::Rinsing));
    assert_eq!(machine.front.state(), Some(&lid::State::Up));
}

// sotu[verify root.exit-point]
#[test]
fn a_continuation_that_goes_to_an_exit_point_of_the_parent_ends_the_root_machine() {
    let (mut machine, _) = init(wringer::Wringer::default());

    run(&mut machine, wringer::Input::Order(Order::Drain));
    let (result, trace) = send(&mut machine, wringer::Input::Jam(Jam));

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
        Some(Termination::Exited(wringer::Exit::Out))
    ));
}

#[test]
fn a_failing_exit_behavior_of_the_submachine_state_fails_the_transition_of_the_parent() {
    // The target of the continuation is the terminate pseudostate for `Close`
    // and an exit point of the wringer for `Jam`.
    for (event, effect) in [
        (wringer::Input::Close(Close), "lid.close"),
        (wringer::Input::Jam(Jam), "lid.jam"),
    ] {
        let (mut machine, _) = init(wringer::Wringer::default());

        run(&mut machine, wringer::Input::Order(Order::Drain));
        machine.fail_exit = true;
        let (result, trace) = send(&mut machine, event);

        let Err(Failure::Execution(failed)) = result else {
            panic!("{result:?}");
        };

        assert_eq!(failed.error, wringer::Error::Exit);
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
    let (mut machine, _) = init(wringer::Wringer::default());

    run(&mut machine, wringer::Input::Order(Order::Drain));
    machine.fail_effect = true;
    let (result, trace) = send(&mut machine, wringer::Input::Jam(Jam));

    let Err(Failure::Execution(failed)) = result else {
        panic!("{result:?}");
    };

    // The lid finished its transition before the continuation ran, so the
    // failure is a failure of the transition of the wringer.
    assert_eq!(failed.error, wringer::Error::Effect);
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
