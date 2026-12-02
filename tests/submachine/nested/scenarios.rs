//! Scenarios of the nested fixture across two submachine boundaries.
//!
//! Each of the three machines has an error type of its own. Each test asserts
//! the complete trace, the result of the step and the configuration, with
//! literal values. The blocking and the awaitable fixture include this file.
//! The module that includes it defines the types of the machines and the
//! functions `started`, `started_with` and `send`.

use sotu::{Failure, Response};

use super::{Error, Input, State, inner, middle, send, started};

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
    let configuration = machine.state().cloned();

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
    assert_eq!(
        configuration,
        Some(State::Hosted(Some(middle::State::Nested(Some(
            inner::State::Run
        )))))
    );
    assert_eq!(machine.state(), configuration.as_ref());
    assert!(!machine.is_poisoned());

    // The machine stays active and handles the next event normally.
    let (next, next_trace) = send(
        &mut machine,
        Input::Down(middle::Input::Down(inner::Input::Ping)),
    );

    assert!(matches!(next, Ok(Response::Consumed)), "{next:?}");
    assert_eq!(next_trace, ["run.event"]);
}
