//! Tests of the state that a caller gives to the operation `enter`.
//!
//! The operation needs the variant of the submachine state that it enters. A
//! state of another kind is a logic error. A debug build asserts, and a release
//! build makes the state the leaf as it is.

#[cfg(not(debug_assertions))]
use sotu::submachine::Entered;
use sotu::submachine::awaitable;

use super::bindings::DockA;
#[cfg(not(debug_assertions))]
use super::child;
use super::parent::{Parent, State};
use crate::pending::block_on;

#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "the operation `enter` needs the state of its submachine state")]
fn entering_with_a_state_that_is_not_a_submachine_state_asserts_in_a_debug_build() {
    let mut parent = Parent::default();
    let mut trace = Vec::new();

    let _ = block_on(awaitable::enter::<DockA, _, _>(
        &mut parent,
        State::Idle,
        None,
        &mut trace,
    ));
}

#[cfg(not(debug_assertions))]
#[test]
fn entering_with_a_state_that_is_not_a_submachine_state_returns_it_in_a_release_build() {
    let mut parent = Parent::default();
    let mut trace = Vec::new();

    let entered = block_on(awaitable::enter::<DockA, _, _>(
        &mut parent,
        State::Idle,
        None,
        &mut trace,
    ));

    // The engine does not check the state in a release build. It enters the
    // child and returns the state as it is.
    assert!(matches!(entered, Ok(Entered::State(State::Idle))));
    assert_eq!(parent.dock_a.state(), Some(&child::State::Leaf));
}
