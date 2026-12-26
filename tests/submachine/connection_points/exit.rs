//! Tests of a generated parent that continues after a generated child leaves
//! through an exit point.
//!
//! The scenarios run in each combination of modes, with the same steps and the
//! same expected traces.

use sotu::{Failure, Response};

use super::lid;
use super::rig::{init, run, send};
use super::washer::{Error, Input, State, Washer};
use crate::signal::{Break, Close, Jam, Latch, Order, Seal, Sort};

// uml[verify sm.sub.connection-point-reference]
// uml[verify sm.sub.submachine-exit]
// sotu[verify submachine.continuation]
#[test]
fn the_lid_closes_and_the_washer_ends_in_washing() {
    let (mut machine, _) = init(Washer::default());

    let trace = run(&mut machine, Input::Order(Order::Fill));

    assert_eq!(trace, ["idle.event", "fill", "filling.entry"]);

    let (result, trace) = send(&mut machine, Input::Close(Close));

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    // The handler of the lid selects the transition. The lid exits, then the
    // effect of the lid runs, then the submachine state exits. The effect of
    // the continuation runs after all exits and before the entry of the target.
    assert_eq!(
        trace,
        [
            "up.event",
            "up.exit",
            "lid.close",
            "filling.exit",
            "washer.start",
            "washing.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Washing));
    assert_eq!(machine.front.state(), None);
}

// uml[verify sm.sub.submachine-exit]
#[test]
fn a_lid_that_reaches_its_final_state_completes_the_washer_without_an_exit_point() {
    let (mut machine, _) = init(Washer::default());

    run(&mut machine, Input::Order(Order::Fill));
    let (result, trace) = send(&mut machine, Input::Seal(Seal));

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    // No continuation maps an exit point, because the lid leaves through its
    // final state and not through an exit point. The completion function of
    // `Filling` answers in the same step, and its transition leaves the
    // submachine state: the lid exits, then `Filling` exits, and then the effect
    // of the completion function runs.
    assert_eq!(
        trace,
        [
            "up.event",
            "up.exit",
            "lid.seal",
            "filling.completion",
            "filling.exit",
            "washer.sealed",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Idle));
}

// sotu[verify submachine.continuation]
#[test]
fn the_continuation_maps_each_exit_point_of_the_lid_to_its_own_target() {
    let (mut machine, _) = init(Washer::default());

    run(&mut machine, Input::Order(Order::Fill));
    let (result, trace) = send(&mut machine, Input::Jam(Jam));

    // The exit point `Jammed` maps to `Idle`, and the exit point `Closed` maps
    // to `Washing` in the test above. The handler of `Filling` does not see the
    // event, because the lid consumed it.
    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    assert_eq!(
        trace,
        [
            "up.event",
            "up.exit",
            "lid.jam",
            "filling.exit",
            "washer.jam",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Idle));
    assert_eq!(machine.front.state(), None);
}

// sotu[verify submachine.continuation]
#[test]
fn a_continuation_that_targets_a_choice_runs_the_choice_after_the_lid_exited() {
    let (mut machine, _) = init(Washer::default());

    run(&mut machine, Input::Order(Order::Drain));
    let (result, trace) = send(&mut machine, Input::Close(Close));

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    // The choice reads the data of the washer after the lid and `Draining`
    // exited. The effect that the choice returned runs after it.
    assert_eq!(
        trace,
        [
            "up.event",
            "up.exit",
            "lid.close",
            "checked.closed",
            "washer.reset",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Idle));
    assert_eq!(machine.back.state(), None);
}

// sotu[verify submachine.continuation]
#[test]
fn a_choice_that_fails_after_the_lid_exited_fails_the_transition_of_the_washer() {
    let washer = Washer {
        refuse: true,
        ..Washer::default()
    };
    let (mut machine, _) = init(washer);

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

// sotu[verify error.submachine]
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

#[test]
fn an_error_of_the_lid_converts_into_the_error_of_the_washer() {
    let (mut machine, _) = init(Washer::default());

    run(&mut machine, Input::Order(Order::Fill));
    let (result, trace) = send(&mut machine, Input::Break(Break));

    let Err(Failure::Selection { error, .. }) = result else {
        panic!("{result:?}");
    };

    assert_eq!(error, Error::Lid(lid::Fault));
    assert_eq!(trace, ["up.event"]);
}
