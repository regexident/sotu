//! Tests of the logic errors at the boundary of a generated submachine state.
//!
//! A submachine state is not a composite state, so it cannot answer a local
//! transition. The operation `enter` needs the variant of its submachine state.
//! A debug build asserts on both errors. A release build takes the local
//! transition as an external transition, and `enter` returns the state that the
//! caller gave. The scenarios run in each combination of modes, with the same
//! steps and the same expected traces.

#[cfg(not(debug_assertions))]
use sotu::Response;
#[cfg(not(debug_assertions))]
use sotu::submachine::Entered;

#[cfg(not(debug_assertions))]
use super::door;
#[cfg(not(debug_assertions))]
use super::rig::send;
use super::rig::{enter_loading, init, run};
use super::signal::Command;
use super::washer::{Input, State, Washer};

// MARK: Local transition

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

// MARK: The operation `enter`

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
