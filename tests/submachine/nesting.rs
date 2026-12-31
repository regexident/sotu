//! Tests of a generated parent whose generated child runs a generated child of
//! its own.
//!
//! The outer submachine state is in a composite state. An event goes down one
//! level at a time and comes back up if no state of a lower level handles it.
//! The machine that selected the failing transition recovers. If it has no
//! recovery function, or its recovery fails, the failure is a failure of the
//! transition of its parent. The scenarios run in each combination of modes,
//! with the same steps and the same expected traces.

use sotu::{Failure, Response, Termination};

use super::rig::{StateMachine, init, run, send};
use super::states::door;
use super::states::dryer;
use super::states::hatch;
use super::states::laundry::{Error, Input, Laundry, State};
use super::states::signal::{Command, Halt, Jam, Open};
use super::states::washer;

/// Returns a laundry whose washer has entered `Loading`.
fn laundry_in_loading(laundry: Laundry) -> StateMachine<Laundry> {
    let (mut machine, _) = init(laundry);

    run(&mut machine, Input::Command(Command::Fill));

    machine
}

#[test]
fn the_initial_transition_into_a_submachine_state_runs_the_initial_transition_of_each_level() {
    let (mut machine, trace) = init(Laundry::default());

    assert_eq!(trace, ["cellar.entry", "washing.entry", "idle.entry"]);
    assert_eq!(machine.state(), Some(&State::Washing));
    assert_eq!(machine.washer.state(), Some(&washer::State::Idle));

    let trace = run(&mut machine, Input::Command(Command::Fill));

    assert_eq!(
        trace,
        [
            "idle.event",
            "idle.exit",
            "fill",
            "loading.entry",
            "closed.entry"
        ]
    );
    assert_eq!(machine.washer.state(), Some(&washer::State::Loading));
    assert_eq!(machine.washer.door.state(), Some(&door::State::Closed));
}

#[test]
fn an_event_goes_down_two_levels_and_comes_back_up_if_the_lowest_level_does_not_carry_it() {
    let mut machine = laundry_in_loading(Laundry::default());

    let (open, open_trace) = send(&mut machine, Input::Open(Open));
    let (again, again_trace) = send(&mut machine, Input::Open(Open));
    let (rinse, rinse_trace) = send(&mut machine, Input::Command(Command::Rinse));

    assert!(matches!(open, Ok(Response::Transitioned)), "{open:?}");
    assert_eq!(
        open_trace,
        ["closed.event", "closed.exit", "open", "opened.entry"]
    );
    // The open door handles the event, and no upper level sees it.
    assert!(matches!(again, Ok(Response::Consumed)), "{again:?}");
    assert_eq!(again_trace, ["opened.event"]);
    // The door does not carry `Rinse`, so the submachine state of the washer
    // handles it.
    assert!(matches!(rinse, Ok(Response::Consumed)), "{rinse:?}");
    assert_eq!(rinse_trace, ["loading.event"]);
}

// sotu[verify root.terminate]
#[test]
fn terminate_at_the_second_level_ends_the_root_without_any_exit_behavior() {
    let mut machine = laundry_in_loading(Laundry::default());

    let (result, trace) = send(&mut machine, Input::Halt(Halt));

    assert!(matches!(result, Ok(Response::Terminated)), "{result:?}");
    // No exit behavior of the door, the washer or the laundry runs.
    assert_eq!(trace, ["closed.event", "halt"]);
    assert_eq!(machine.state(), None);
    assert!(!machine.is_poisoned());
    assert!(matches!(
        machine.termination(),
        Some(Termination::Terminated)
    ));
}

// uml[verify sm.sub.submachine-exit]
#[test]
fn a_transition_out_of_the_outer_submachine_state_exits_each_level_innermost_first() {
    let mut machine = laundry_in_loading(Laundry::default());

    let (result, trace) = send(&mut machine, Input::Command(Command::Drain));

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    // No state of the washer handles `Drain` in `Loading`. The door exits
    // first, then `Loading`, then `Washing`, then `Cellar`.
    assert_eq!(
        trace,
        [
            "loading.event",
            "washing.event",
            "closed.exit",
            "loading.exit",
            "washing.exit",
            "cellar.exit",
            "rest",
            "resting.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Resting));
    assert_eq!(machine.washer.state(), None);
}

// MARK: Recovery at each level

// sotu[verify error.submachine+1]
#[test]
fn a_failing_entry_two_levels_down_is_a_failure_of_the_outer_machine_only() {
    let (mut machine, _) = init(Laundry::default());

    run(&mut machine, Input::Command(Command::Stop));
    let (result, trace) = send(&mut machine, Input::Command(Command::Load));

    let Err(Failure::Execution(failed)) = result else {
        panic!("{result:?}");
    };

    // The entry point of the washer goes to `Loading` through an entry point of
    // the door, whose effect fails while the laundry enters the washer. Each
    // level converts the error. The washer and the door have recovery
    // functions, and they do not run.
    assert_eq!(
        failed.error,
        Error::Washer(washer::Error::Door(door::Fault::Effect))
    );
    assert!(failed.recovered);
    assert_eq!(
        trace,
        [
            "resting.event",
            "launder",
            "cellar.entry",
            "washing.entry",
            "washer.load",
            "loading.entry",
            "fail",
            "laundry.recovery",
            "resting.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Resting));
    assert_eq!(machine.washer.state(), None);
    assert_eq!(machine.washer.seen, None);
    assert_eq!(machine.washer.door.seen, None);
}

// sotu[verify error.submachine+1]
#[test]
fn the_innermost_of_three_machines_recovers_from_a_failure_in_its_own_transition() {
    let mut machine = laundry_in_loading(Laundry::default());

    let (result, trace) = send(&mut machine, Input::Jam(Jam));

    let Err(Failure::Execution(failed)) = result else {
        panic!("{result:?}");
    };

    // The error crosses two boundaries, and the recovery functions of the washer
    // and of the laundry do not run.
    assert_eq!(
        failed.error,
        Error::Washer(washer::Error::Door(door::Fault::Effect))
    );
    assert!(failed.recovered);
    assert_eq!(
        trace,
        [
            "closed.event",
            "closed.exit",
            "fail",
            "door.recovery",
            "closed.entry"
        ]
    );
    assert_eq!(machine.washer.state(), Some(&washer::State::Loading));
    assert_eq!(machine.washer.door.state(), Some(&door::State::Closed));
    // The door receives the error in its own type.
    assert_eq!(machine.washer.door.seen, Some(door::Fault::Effect));
    assert_eq!(machine.washer.seen, None);
    assert_eq!(machine.seen, None);
    assert_eq!(machine.state(), Some(&State::Washing));

    // The submachine state of the washer is still active.
    let next = run(&mut machine, Input::Command(Command::Rinse));

    assert_eq!(next, ["loading.event"]);
}

// sotu[verify error.submachine+1]
#[test]
fn the_middle_machine_recovers_if_the_innermost_machine_has_no_recovery_function() {
    let (mut machine, _) = init(Laundry::default());

    run(&mut machine, Input::Command(Command::Drain));
    let (result, trace) = send(&mut machine, Input::Jam(Jam));

    let Err(Failure::Execution(failed)) = result else {
        panic!("{result:?}");
    };

    let hatch_fault = washer::Error::Hatch(hatch::Fault::Effect);

    assert_eq!(failed.error, Error::Washer(hatch_fault));
    assert!(failed.recovered);
    assert_eq!(
        trace,
        [
            "shut.event",
            "shut.exit",
            "fail",
            "washer.recovery",
            "idle.entry"
        ]
    );
    assert_eq!(machine.washer.seen, Some(hatch_fault));
    assert_eq!(machine.seen, None);
    assert_eq!(machine.state(), Some(&State::Washing));
    assert_eq!(machine.washer.state(), Some(&washer::State::Idle));
    assert_eq!(machine.washer.hatch.state(), None);

    // The submachine state of the laundry is still active. Its handler and the
    // handler of its composite state see an event that the washer does not
    // handle.
    let (next, next_trace) = send(&mut machine, Input::Command(Command::Rinse));

    assert!(matches!(next, Ok(Response::Discarded)), "{next:?}");
    assert_eq!(next_trace, ["idle.event", "washing.event", "cellar.event"]);
}

// sotu[verify error.submachine+1]
#[test]
fn the_outer_machine_recovers_if_no_lower_machine_has_a_recovery_function() {
    let (mut machine, _) = init(Laundry::default());

    run(&mut machine, Input::Command(Command::Stop));
    run(&mut machine, Input::Command(Command::Drain));
    run(&mut machine, Input::Command(Command::Drain));
    let (result, trace) = send(&mut machine, Input::Jam(Jam));

    let Err(Failure::Execution(failed)) = result else {
        panic!("{result:?}");
    };

    let dryer_fault = Error::Dryer(dryer::Error::Hatch(hatch::Fault::Effect));

    assert_eq!(failed.error, dryer_fault);
    assert!(failed.recovered);
    // The recovery drops the configuration of the dryer and of its hatch.
    assert_eq!(
        trace,
        [
            "shut.event",
            "shut.exit",
            "fail",
            "laundry.recovery",
            "resting.entry"
        ]
    );
    assert_eq!(machine.seen, Some(dryer_fault));
    assert_eq!(machine.state(), Some(&State::Resting));
    assert_eq!(machine.dryer.state(), None);

    let (next, next_trace) = send(&mut machine, Input::Command(Command::Rinse));

    assert!(matches!(next, Ok(Response::Discarded)), "{next:?}");
    assert_eq!(next_trace, ["resting.event"]);
}

// sotu[verify error.submachine+1]
#[test]
fn a_continuation_after_a_recovery_goes_on_to_the_exit_point_of_a_parent_that_is_a_child() {
    let mut machine = laundry_in_loading(Laundry::default());

    machine.washer.door.recovery = door::Recovery::Leave;
    machine.washer.door.quits = true;
    let (result, trace) = send(&mut machine, Input::Jam(Jam));

    let Err(Failure::Execution(failed)) = result else {
        panic!("{result:?}");
    };

    let door_fault = Error::Washer(washer::Error::Door(door::Fault::Effect));

    assert_eq!(failed.error, door_fault);
    assert!(failed.recovered);
    // The washer maps the exit point of the door to its own exit point, and the
    // laundry continues. Neither of them recovers.
    assert_eq!(
        trace,
        [
            "closed.event",
            "closed.exit",
            "fail",
            "door.recovery",
            "door.out",
            "loading.exit",
            "unload",
            "washing.exit",
            "cellar.exit",
            "land",
            "resting.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Resting));
    assert_eq!(machine.washer.state(), None);
    assert_eq!(machine.washer.door.state(), None);
    assert_eq!(machine.washer.seen, None);
    assert_eq!(machine.seen, None);
}

// sotu[verify submachine.record+1]
#[test]
fn a_recovery_of_a_child_into_an_exit_point_keeps_the_record_of_its_own_child() {
    let (mut machine, _) = init(Laundry::default());

    machine.washer.gives_up = true;
    machine.washer.door.quits = true;
    run(&mut machine, Input::Command(Command::Drain));
    let (result, trace) = send(&mut machine, Input::Jam(Jam));

    let Err(Failure::Execution(failed)) = result else {
        panic!("{result:?}");
    };

    assert!(failed.recovered);
    // The washer recovers into its door, which leaves at once, so the washer
    // leaves through its exit point. No state of the washer is active then.
    assert_eq!(
        trace,
        [
            "shut.event",
            "shut.exit",
            "fail",
            "washer.recovery",
            "loading.entry",
            "door.open",
            "opened.entry",
            "opened.completion",
            "opened.exit",
            "leave",
            "loading.exit",
            "unload",
            "washing.exit",
            "cellar.exit",
            "land",
            "resting.entry",
        ]
    );

    machine.washer.door.quits = false;
    run(&mut machine, Input::Command(Command::Recall));
    let trace = run(&mut machine, Input::Command(Command::Recall));

    // The history of `Tub` restores the door at `Opened`, which the door left
    // through its exit point.
    assert_eq!(
        trace,
        [
            "idle.event",
            "idle.exit",
            "recall",
            "loading.entry",
            "opened.entry",
        ]
    );
    assert_eq!(machine.washer.door.state(), Some(&door::State::Opened));
}
