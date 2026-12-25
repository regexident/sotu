//! Tests of a generated parent whose generated child runs a generated child of
//! its own.
//!
//! The outer submachine state is in a composite state. An event goes down one
//! level at a time and comes back up if no state of a lower level handles it.
//! The scenarios run in each combination of modes, with the same steps and the
//! same expected traces.

use sotu::{Response, Termination};

use super::door;
use super::laundry::{Input, Laundry, State};
use super::rig::{StateMachine, init, run, send};
use super::signal::{Command, Halt, Open};
use super::washer;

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
