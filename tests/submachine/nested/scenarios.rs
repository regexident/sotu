//! Scenarios of the nested fixture across two submachine boundaries.
//!
//! Each of the three machines has an error type of its own. Each test asserts
//! the complete trace, the result of the step and the configuration, with
//! literal values. The blocking and the awaitable fixture include this file.
//! The module that includes it defines the types of the machines and the
//! functions `started`, `started_with` and `send`.

use sotu::{Failed, Failure, Response};

use super::{Error, Input, State, Top, inner, middle, send, started, started_with};

/// Returns the failure that a step must have reported.
fn execution_failure(result: Result<Response<Top>, Failure<Top>>) -> Failed<Error> {
    match result {
        Err(Failure::Execution(failed)) => failed,
        other => panic!("{other:?}"),
    }
}

/// The input that makes `Run` of `Inner` take a transition with a failing
/// effect.
fn break_inner() -> Input {
    Input::Down(middle::Input::Down(inner::Input::Break))
}

#[test]
fn a_transition_out_of_the_outer_submachine_state_exits_each_level_innermost_first() {
    let (mut machine, _) = started();

    let (result, trace) = send(&mut machine, Input::Leave);

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    // `Inner` exits first, then the submachine state of `Middle` exits, then
    // the submachine state of `Top`, then the composite state that contains it.
    assert_eq!(
        trace,
        [
            "hosted.event",
            "run.exit",
            "nested.exit",
            "hosted.exit",
            "frame.exit",
            "leave",
            "idle.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Idle));
    assert!(!machine.is_poisoned());
}

// sotu[verify error.selection]
#[test]
fn a_failing_handler_in_the_innermost_machine_returns_the_event_and_error_of_the_root() {
    let (mut machine, _) = started();

    let (result, trace) = send(
        &mut machine,
        Input::Down(middle::Input::Down(inner::Input::Boom)),
    );

    let Err(Failure::Selection { error, event }) = result else {
        panic!("{result:?}");
    };

    // The event is embedded once at each boundary and the error is converted
    // once at each boundary.
    assert_eq!(
        error,
        Error::Middle(middle::Error::Inner(inner::Error::Handler))
    );
    assert_eq!(event, Input::Down(middle::Input::Down(inner::Input::Boom)));
    // No further function runs: neither `Middle` nor `Top` selects.
    assert_eq!(trace, ["run.event"]);
    assert_eq!(machine.state(), Some(&State::Hosted));
    assert_eq!(machine.middle.state(), Some(&middle::State::Nested));
    assert_eq!(machine.middle.inner.state(), Some(&inner::State::Run));
    assert!(!machine.is_poisoned());

    // The machine stays active and handles the next event normally.
    let (next, next_trace) = send(
        &mut machine,
        Input::Down(middle::Input::Down(inner::Input::Ping)),
    );

    assert!(matches!(next, Ok(Response::Consumed)), "{next:?}");
    assert_eq!(next_trace, ["run.event"]);
}

// MARK: Failure in a transition of the innermost machine

// sotu[verify error.submachine]
#[test]
fn the_innermost_machine_recovers_from_a_failure_in_its_own_transition() {
    let mut top = Top::default();
    top.middle.inner.recoverable = true;
    top.middle.recoverable = true;
    top.recoverable = true;
    let (mut machine, _) = started_with(top);

    let (result, trace) = send(&mut machine, break_inner());

    let failed = execution_failure(result);

    // The error crosses two boundaries, and `Inner` sees it unconverted.
    assert_eq!(
        failed.error,
        Error::Middle(middle::Error::Inner(inner::Error::Effect))
    );
    assert!(failed.recovered);
    assert_eq!(machine.middle.inner.seen, Some(inner::Error::Effect));
    // The recovery functions of `Middle` and `Top` do not run.
    assert_eq!(machine.middle.seen, None);
    assert_eq!(machine.seen, None);
    assert_eq!(
        trace,
        [
            "run.event",
            "run.exit",
            "fail",
            "inner.recovery",
            "idle.entry"
        ]
    );
    // Both submachine states stay active, and `Inner` is in its recovery target.
    assert_eq!(machine.state(), Some(&State::Hosted));
    assert_eq!(machine.middle.state(), Some(&middle::State::Nested));
    assert_eq!(machine.middle.inner.state(), Some(&inner::State::Idle));
    assert!(!machine.is_poisoned());

    // The submachine state of `Middle` is active, so it handles its own event.
    let (next, next_trace) = send(&mut machine, Input::Down(middle::Input::Own));

    assert!(matches!(next, Ok(Response::Consumed)), "{next:?}");
    assert_eq!(next_trace, ["middle.event"]);
}

// sotu[verify error.submachine]
#[test]
fn the_middle_machine_recovers_if_the_innermost_machine_has_no_recovery_function() {
    let mut top = Top::default();
    top.middle.recoverable = true;
    top.recoverable = true;
    let (mut machine, _) = started_with(top);

    let (result, trace) = send(&mut machine, break_inner());

    let failed = execution_failure(result);

    assert_eq!(
        failed.error,
        Error::Middle(middle::Error::Inner(inner::Error::Effect))
    );
    assert!(failed.recovered);
    // The recovery function of `Top` does not run.
    assert_eq!(machine.seen, None);
    // `Middle` sees the error of `Inner` converted once. `Inner` has no
    // recovery function.
    assert_eq!(
        machine.middle.seen,
        Some(middle::Error::Inner(inner::Error::Effect))
    );
    assert_eq!(machine.middle.inner.seen, None);
    // The recovery drops the configuration of `Inner` and runs no exit behavior.
    assert_eq!(
        trace,
        [
            "run.event",
            "run.exit",
            "fail",
            "middle.recovery",
            "resting.entry"
        ]
    );
    assert_eq!(machine.state(), Some(&State::Hosted));
    assert_eq!(machine.middle.state(), Some(&middle::State::Resting));
    assert_eq!(machine.middle.inner.state(), None);
    assert!(!machine.is_poisoned());

    // The submachine state of `Top` is still active: its handler and the handler
    // of its composite state see an event that `Middle` does not handle.
    let (next, next_trace) = send(&mut machine, Input::Down(middle::Input::Own));

    assert!(matches!(next, Ok(Response::Discarded)), "{next:?}");
    assert_eq!(next_trace, ["resting.event", "hosted.event", "frame.event"]);
}

// sotu[verify error.submachine]
#[test]
fn the_top_machine_recovers_if_no_lower_machine_has_a_recovery_function() {
    let top = Top {
        recoverable: true,
        ..Top::default()
    };
    let (mut machine, _) = started_with(top);

    let (result, trace) = send(&mut machine, break_inner());

    let failed = execution_failure(result);

    assert_eq!(
        failed.error,
        Error::Middle(middle::Error::Inner(inner::Error::Effect))
    );
    assert!(failed.recovered);
    // `Top` sees the error of `Inner` converted twice.
    assert_eq!(
        machine.seen,
        Some(Error::Middle(middle::Error::Inner(inner::Error::Effect)))
    );
    assert_eq!(machine.middle.seen, None);
    assert_eq!(machine.middle.inner.seen, None);
    // The recovery drops the configuration of `Inner`, `Middle` and the two
    // submachine states. No exit behavior of `Inner`, `Middle` or `Top` runs
    // after the failure.
    assert_eq!(
        trace,
        [
            "run.event",
            "run.exit",
            "fail",
            "top.recovery",
            "idle.entry"
        ]
    );
    assert_eq!(machine.state(), Some(&State::Idle));
    assert!(!machine.is_poisoned());

    // The machine is active in its recovery target.
    let (next, next_trace) = send(&mut machine, Input::Leave);

    assert!(matches!(next, Ok(Response::Discarded)), "{next:?}");
    assert_eq!(next_trace, ["idle.event"]);
}

#[test]
fn a_failure_in_a_transition_of_the_innermost_machine_poisons_the_root_if_no_machine_recovers() {
    let (mut machine, _) = started();

    let (result, trace) = send(&mut machine, break_inner());

    let failed = execution_failure(result);

    assert_eq!(
        failed.error,
        Error::Middle(middle::Error::Inner(inner::Error::Effect))
    );
    assert!(!failed.recovered);
    assert_eq!(trace, ["run.event", "run.exit", "fail"]);
    assert_eq!(machine.state(), None);
    assert!(machine.is_poisoned());
}
