//! Tests of the failures that happen while a generated parent runs a generated
//! child.
//!
//! The innermost machine that selected the failing transition and has a
//! recovery function recovers. A failure while the parent enters or exits the
//! child is a failure of the parent, also if the child has a recovery function.
//! The error of a child converts into the error of the parent with `From`.
//!
//! The boundary also has two logic errors. A submachine state is not a composite
//! state, so it cannot answer a local transition. The operation `enter` needs the
//! variant of its submachine state. A debug build asserts on both errors. A
//! release build takes the local transition as an external transition, and
//! `enter` returns the state that the caller gave.

#[cfg(not(debug_assertions))]
use sotu::submachine::Entered;
use sotu::{Failed, Failure, Response, Termination};

use super::rig::{StateMachine, enter_loading, init, run, send};
use super::states::bay::{self, Bay};
use super::states::door;
use super::states::pump;
use super::states::signal::{Close, Command, Jam, Open};
use super::states::washer::{Error, Input, State, Washer};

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

// sotu[verify error.submachine]
#[test]
fn a_child_that_recovers_into_a_final_state_completes_the_submachine_state() {
    let mut washer = Washer::default();
    washer.door.recovery = door::Recovery::Sealed;
    let mut machine = loading(washer);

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
            "loading.completion",
            "loading.exit",
            "loading.completed",
            "idle.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Idle));
    assert_eq!(machine.door.state(), None);
    assert_eq!(machine.seen, None);
}

#[test]
fn a_child_that_recovers_into_terminate_ends_the_root_machine_and_reports_the_failure() {
    let mut washer = Washer::default();
    washer.door.recovery = door::Recovery::Terminate;
    let mut machine = loading(washer);

    let (result, trace) = send(&mut machine, Input::Jam(Jam));

    let failed = execution_failure(result);

    assert_eq!(failed.error, Error::Door(door::Fault::Effect));
    assert!(!failed.recovered);
    // The recovery function of the door runs, and the washer does not recover.
    assert_eq!(
        trace,
        ["closed.event", "closed.exit", "fail", "door.recovery"]
    );
    assert_eq!(machine.state(), None);
    assert!(!machine.is_poisoned());
    assert!(matches!(
        machine.termination(),
        Some(Termination::Terminated)
    ));
    assert_eq!(machine.door.state(), None);
    assert_eq!(machine.seen, None);
}

// sotu[verify error.submachine]
#[test]
fn a_child_that_recovers_from_a_failed_transition_to_its_exit_point_stays_in_the_submachine_state()
{
    // A handler selects the transition to the exit point in the first case, and
    // a completion function selects it in the second.
    let handled = [
        "closed.event",
        "closed.exit",
        "fail",
        "door.recovery",
        "closed.entry",
    ];
    let completed = [
        "closed.event",
        "closed.exit",
        "open",
        "opened.entry",
        "opened.completion",
        "opened.exit",
        "fail",
        "door.recovery",
        "closed.entry",
    ];

    // The same transitions without the failure leave through the exit point.
    let left = [
        "closed.event",
        "closed.exit",
        "leave",
        "loading.exit",
        "depart",
        "idle.entry",
    ];
    let left_after_completion = [
        "closed.event",
        "closed.exit",
        "open",
        "opened.entry",
        "opened.completion",
        "opened.exit",
        "leave",
        "loading.exit",
        "depart",
        "idle.entry",
    ];

    for (event, again, expected, success) in [
        (Input::Jam(Jam), Input::Jam(Jam), &handled[..], &left[..]),
        (
            Input::Open(Open),
            Input::Open(Open),
            &completed[..],
            &left_after_completion[..],
        ),
    ] {
        let mut washer = Washer::default();
        washer.door.leaves = true;
        washer.door.jams = true;
        let mut machine = loading(washer);

        let (result, trace) = send(&mut machine, event);

        let failed = execution_failure(result);

        assert_eq!(failed.error, Error::Door(door::Fault::Effect));
        assert!(failed.recovered);
        // The continuation of `Loading` does not run, and `Loading` does not
        // exit.
        assert_eq!(trace, expected);
        assert_eq!(machine.state(), Some(&State::Loading));
        assert_eq!(machine.door.state(), Some(&door::State::Closed));
        assert_eq!(machine.seen, None);

        // The door works again after its recovery.
        machine.door.jams = false;
        let (result, trace) = send(&mut machine, again);

        assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
        assert_eq!(trace, success);
        assert_eq!(machine.state(), Some(&State::Idle));
        assert_eq!(machine.door.state(), None);
    }
}

#[test]
fn a_recovery_target_of_the_child_that_is_an_exit_point_is_a_failure_of_the_parent() {
    let mut washer = Washer::default();
    washer.door.recovery = door::Recovery::Leave;
    let mut machine = loading(washer);

    let (result, trace) = send(&mut machine, Input::Jam(Jam));

    let failed = execution_failure(result);

    assert_eq!(failed.error, Error::Door(door::Fault::Effect));
    assert!(failed.recovered);
    // The continuation of `Loading` does not map the exit point of a recovery.
    // The washer takes the failure as a failure of its own transition.
    assert_eq!(
        trace,
        [
            "closed.event",
            "closed.exit",
            "fail",
            "door.recovery",
            "door.out",
            "washer.recovery",
            "idle.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Idle));
    assert_eq!(machine.door.state(), None);
    assert_eq!(machine.seen, Some(Error::Door(door::Fault::Effect)));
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

// sotu[verify error.submachine]
#[test]
fn a_failing_exit_of_the_child_is_a_failure_of_the_parent_that_exits_it() {
    let mut bay = Bay::default();
    bay.dock_a.fail_exit = true;
    let (mut machine, _) = init(bay);

    run(&mut machine, bay::Input::Command(bay::Command::EnterA));
    let (result, trace) = send(&mut machine, bay::Input::Command(bay::Command::Leave));

    let Err(Failure::Execution(failed)) = result else {
        panic!("{result:?}");
    };

    assert_eq!(failed.error, bay::Error::Pump(pump::Fault::Exit));
    assert!(failed.recovered);
    // The recovery function of the parent applies, and the one of the pump
    // does not, although the pump has one. The failure stops the exit: no
    // exit behavior of the pump, of the submachine state or of the composite
    // state runs after the failing one, and the effect does not run.
    assert_eq!(
        trace,
        [
            "a.event",
            "group.event",
            "leaf.exit",
            "parent.recovery",
            "idle.entry"
        ]
    );
    assert_eq!(machine.seen, Some(bay::Error::Pump(pump::Fault::Exit)));
    assert_eq!(machine.state(), Some(&bay::State::Idle));
    assert!(!machine.is_poisoned());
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

// sotu[verify error.completion]
#[test]
fn a_failing_completion_function_after_a_transition_of_the_child_keeps_the_entered_leaf() {
    let mut washer = Washer::default();
    washer.door.fail_completion = true;
    let (mut machine, _) = init(washer);

    // The completion function also fails while the parent enters the door.
    let (entered, _) = send(&mut machine, Input::Command(Command::Fill));
    assert!(
        matches!(entered, Err(Failure::Completion { .. })),
        "{entered:?}"
    );
    run(&mut machine, Input::Open(Open));

    let (result, trace) = send(&mut machine, Input::Close(Close));

    let Err(Failure::Completion { error }) = result else {
        panic!("{result:?}");
    };

    assert_eq!(error, Error::Door(door::Fault::Completion));
    assert_eq!(
        trace,
        [
            "opened.event",
            "opened.exit",
            "close",
            "closed.entry",
            "closed.completion",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Loading));
    assert_eq!(machine.door.state(), Some(&door::State::Closed));
    assert!(!machine.is_poisoned());
    assert!(machine.termination().is_none());

    let next = run(&mut machine, Input::Close(Close));

    assert_eq!(next, ["closed.event", "loading.event"]);
}

#[test]
fn a_failing_completion_function_of_the_child_after_an_entry_point_keeps_the_entered_leaf() {
    let mut washer = Washer::default();
    washer.door.fail_completion = true;
    let (mut machine, _) = init(washer);

    let (result, trace) = send(&mut machine, Input::Command(Command::Reload));

    let Err(Failure::Completion { error }) = result else {
        panic!("{result:?}");
    };

    assert_eq!(error, Error::Door(door::Fault::Completion));
    assert_eq!(
        trace,
        [
            "idle.event",
            "idle.exit",
            "reload",
            "loading.entry",
            "door.shut",
            "closed.entry",
            "closed.completion",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Loading));
    assert_eq!(machine.door.state(), Some(&door::State::Closed));
    assert!(!machine.is_poisoned());
    assert!(machine.termination().is_none());

    // The completion event is consumed, so the next step leaves the child
    // without a second completion.
    let next = run(&mut machine, Input::Command(Command::Stop));

    assert_eq!(
        next,
        [
            "loading.event",
            "closed.exit",
            "loading.exit",
            "stop",
            "idle.entry"
        ]
    );
}

// MARK: Logic errors at the boundary

#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "ill-formed local transition")]
fn a_submachine_state_that_answers_a_local_transition_asserts_in_a_debug_build() {
    let (mut machine, _) = init(Washer::default());

    run(&mut machine, Input::Command(Command::Fill));
    let _ = run(&mut machine, Input::Command(Command::Restart));
}

// sotu[verify illformed.local]
#[cfg(not(debug_assertions))]
#[test]
fn a_submachine_state_that_answers_a_local_transition_takes_an_external_transition_in_a_release_build()
 {
    let (mut machine, _) = init(Washer::default());

    run(&mut machine, Input::Command(Command::Fill));
    let (result, trace) = send(&mut machine, Input::Command(Command::Restart));

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    assert_eq!(
        trace,
        [
            "loading.event",
            "closed.exit",
            "loading.exit",
            "restart",
            "idle.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Idle));
}

#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "the operation `enter` needs the state of its submachine state")]
fn entering_with_a_state_that_is_not_a_submachine_state_asserts_in_a_debug_build() {
    let mut washer = Washer::default();

    let _ = enter_loading(&mut washer, State::Idle);
}

#[cfg(not(debug_assertions))]
#[test]
fn entering_with_a_state_that_is_not_a_submachine_state_returns_it_in_a_release_build() {
    let mut washer = Washer::default();

    let entered = enter_loading(&mut washer, State::Idle);

    // The operation does not check the state in a release build. It enters the
    // child and returns the state as it is.
    assert!(matches!(entered, Ok(Entered::State(State::Idle))));
    assert_eq!(washer.door.state(), Some(&door::State::Closed));
}
