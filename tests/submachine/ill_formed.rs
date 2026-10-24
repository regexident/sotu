//! Tests of a local transition that a submachine state answers.
//!
//! A submachine state is not a composite state, so it cannot answer a local
//! transition. A debug build asserts. A release build takes the transition as
//! an external transition.

#[cfg(not(debug_assertions))]
use sotu::Response;

#[cfg(not(debug_assertions))]
use super::parent::State;
use super::parent::{Input, Parent};
#[cfg(not(debug_assertions))]
use super::send;
use super::{init, run};

#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "ill-formed local transition")]
fn a_submachine_state_that_answers_a_local_transition_asserts_in_a_debug_build() {
    let (mut machine, _) = init(Parent::default());

    run(&mut machine, Input::ToA);
    let _ = run(&mut machine, Input::Local);
}

// sotu[verify illformed.local]
#[cfg(not(debug_assertions))]
#[test]
fn a_submachine_state_that_answers_a_local_transition_takes_an_external_transition_in_a_release_build()
 {
    let (mut machine, _) = init(Parent::default());

    run(&mut machine, Input::ToA);
    let (result, trace) = send(&mut machine, Input::Local);

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    assert_eq!(
        trace,
        [
            "a.event",
            "leaf.exit",
            "region.exit",
            "a.exit",
            "group.exit",
            "local",
            "idle.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Idle));
}
