//! Tests of the failures that happen while a generated parent runs a generated
//! child.
//!
//! The innermost machine that selected the failing transition and has a
//! recovery function recovers. A failure while the parent enters or exits the
//! child is a failure of the parent, also if the child has a recovery function.
//! The error of a child converts into the error of the parent with `From`.

use sotu::{Failed, Failure, Response, Termination};

use super::door;
use super::dryer::{self, Dryer};
use super::hatch;
use super::rig::{StateMachine, init, run, send};
use super::signal::{Close, Command, Halt, Jam, Slam};
use super::washer::{Error, Input, State, Washer};

/// Returns a machine whose `Loading` is active, with the door in `Closed`.
fn loading(washer: Washer) -> StateMachine<Washer> {
    let (mut machine, _) = init(washer);

    run(&mut machine, Input::Command(Command::Fill));

    machine
}

/// Returns the failure that a step must have reported.
fn execution_failure<M: sotu::Machine>(result: Result<Response<M>, Failure<M>>) -> Failed<M::Error>
where
    Result<Response<M>, Failure<M>>: core::fmt::Debug,
{
    match result {
        Err(Failure::Execution(failed)) => failed,
        other => panic!("{other:?}"),
    }
}

// MARK: Failure in a transition of the child

#[test]
fn a_failing_handler_in_the_child_returns_the_event_of_the_parent_and_changes_nothing() {
    let mut machine = loading(Washer::default());

    let (result, trace) = send(&mut machine, Input::Slam(Slam));

    let Err(Failure::Selection { error, event }) = result else {
        panic!("{result:?}");
    };

    // The failure is not a failure of a transition, so that no recovery runs.
    assert_eq!(error, Error::Door(door::Fault::Handler));
    assert_eq!(event, Input::Slam(Slam));
    assert_eq!(trace, ["closed.event"]);
    assert_eq!(machine.state(), Some(&State::Loading));
    assert_eq!(machine.door.state(), Some(&door::State::Closed));
    assert_eq!(machine.seen, None);
}

// sotu[verify error.submachine]
#[test]
fn a_child_with_a_recovery_function_recovers_from_a_failure_in_its_own_transition() {
    let mut machine = loading(Washer::default());

    let (result, trace) = send(&mut machine, Input::Jam(Jam));

    let failed = execution_failure(result);

    assert_eq!(failed.error, Error::Door(door::Fault::Effect));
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
    assert_eq!(machine.state(), Some(&State::Loading));
    assert_eq!(machine.door.state(), Some(&door::State::Closed));
    assert_eq!(machine.seen, None);
}

// sotu[verify error.submachine]
#[test]
fn a_parent_recovers_from_a_failure_in_a_transition_of_a_child_without_recovery() {
    let (mut machine, _) = init(Washer::default());

    run(&mut machine, Input::Command(Command::Drain));
    let (result, trace) = send(&mut machine, Input::Jam(Jam));

    let failed = execution_failure(result);

    assert_eq!(failed.error, Error::Hatch(hatch::Fault::Effect));
    assert!(failed.recovered);
    // The recovery drops the configuration and runs no exit behavior.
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
    assert_eq!(machine.seen, Some(Error::Hatch(hatch::Fault::Effect)));
    assert_eq!(machine.state(), Some(&State::Idle));
    assert_eq!(machine.hatch.state(), None);
}

#[test]
fn a_failure_in_a_transition_of_a_child_poisons_the_machine_if_no_machine_recovers() {
    let (mut machine, _) = init(Dryer::default());

    let (result, _) = send(&mut machine, dryer::Input::Command(Command::Drain));
    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");

    let (result, trace) = send(&mut machine, dryer::Input::Jam(Jam));

    let failed = execution_failure(result);

    assert_eq!(failed.error, dryer::Error::Hatch(hatch::Fault::Effect));
    assert!(!failed.recovered);
    assert_eq!(trace, ["shut.event", "shut.exit", "fail"]);
    assert_eq!(machine.state(), None);
    assert!(machine.is_poisoned());
    assert_eq!(machine.hatch.state(), None);
}

// MARK: Failure in a transition of the parent

// sotu[verify error.submachine]
#[test]
fn a_failing_entry_of_the_child_is_a_failure_of_the_parent_that_enters_it() {
    let mut washer = Washer::default();
    washer.door.fail_entry = true;
    let (mut machine, _) = init(washer);

    let (result, trace) = send(&mut machine, Input::Command(Command::Fill));

    let failed = execution_failure(result);

    // The door has a recovery function, and the parent recovers.
    assert_eq!(failed.error, Error::Door(door::Fault::Entry));
    assert!(failed.recovered);
    assert_eq!(
        trace,
        [
            "idle.event",
            "idle.exit",
            "fill",
            "loading.entry",
            "closed.entry",
            "washer.recovery",
            "idle.entry",
        ]
    );
    assert_eq!(machine.seen, Some(Error::Door(door::Fault::Entry)));
    assert_eq!(machine.state(), Some(&State::Idle));
}

// MARK: Failure of a completion function

// sotu[verify error.completion]
#[test]
fn a_failing_completion_function_of_the_child_keeps_the_entered_leaf() {
    let mut washer = Washer::default();
    washer.door.fail_completion = true;
    let (mut machine, _) = init(washer);

    let (result, trace) = send(&mut machine, Input::Command(Command::Fill));

    let Err(Failure::Completion { error }) = result else {
        panic!("{result:?}");
    };

    assert_eq!(error, Error::Door(door::Fault::Completion));
    assert_eq!(
        trace,
        [
            "idle.event",
            "idle.exit",
            "fill",
            "loading.entry",
            "closed.entry",
            "closed.completion",
        ]
    );
    // The submachine state is active and holds the leaf that the child entered.
    assert_eq!(machine.state(), Some(&State::Loading));
    assert_eq!(machine.door.state(), Some(&door::State::Closed));
    assert!(!machine.is_poisoned());
    assert!(machine.termination().is_none());

    // The completion event is consumed: the next event does not raise it again.
    let next = run(&mut machine, Input::Close(Close));

    assert_eq!(next, ["closed.event", "loading.event"]);
}

// MARK: Termination

#[test]
fn a_child_that_goes_to_the_terminate_pseudostate_ends_the_root_machine() {
    let mut machine = loading(Washer::default());

    let (result, trace) = send(&mut machine, Input::Halt(Halt));

    assert!(matches!(result, Ok(Response::Terminated)), "{result:?}");
    // No exit behavior runs. The submachine state has no configuration.
    assert_eq!(trace, ["closed.event", "halt"]);
    assert_eq!(machine.state(), None);
    assert!(!machine.is_poisoned());
    assert!(matches!(
        machine.termination(),
        Some(Termination::Terminated)
    ));
}
