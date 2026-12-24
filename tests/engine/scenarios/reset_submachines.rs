//! Tests of the call of `Machine::reset_submachines` by the wrapper.
//!
//! The machine of these tests is in [`crate::machine::reset_submachines`].

use std::vec;

use super::{StateMachine, Uninitialized};
use crate::machine::reset_submachines::Hangar;

/// Returns a machine that ran its initial transition, with a log that holds
/// only the records of the calls that the test makes afterwards.
fn started() -> StateMachine<Hangar> {
    let mut machine = Uninitialized::new(Hangar::default()).init(&mut ());

    machine.log.clear();

    machine
}

#[test]
fn init_resets_the_submachines_once_before_the_initial_transition() {
    let machine = Uninitialized::new(Hangar::default()).init(&mut ());

    assert_eq!(machine.log, vec!["reset_submachines", "idle.entry"]);
}

#[test]
fn try_init_resets_the_submachines_once_before_the_initial_transition() {
    let machine = Uninitialized::new(Hangar::default())
        .try_init(&mut ())
        .unwrap_or_else(|failure| match failure.error {});

    assert_eq!(machine.log, vec!["reset_submachines", "idle.entry"]);
}

// sotu[verify lifecycle.reset]
#[test]
fn reset_resets_the_submachines_once_before_the_initial_transition() {
    let mut machine = started();

    machine.reset(&mut ());

    assert_eq!(machine.log, vec!["reset_submachines", "idle.entry"]);
}

#[test]
fn try_reset_resets_the_submachines_once_before_the_initial_transition() {
    let mut machine = started();

    let result = machine.try_reset(&mut ());

    assert!(result.is_ok());
    assert_eq!(machine.log, vec!["reset_submachines", "idle.entry"]);
}
