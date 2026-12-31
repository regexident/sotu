//! Tests of the data that a simple state holds in its variant.
//!
//! The machine of these tests is in [`crate::machine::data`].

use std::rc::Rc;
use std::vec;

use sotu::Response;

use super::{StateMachine, Uninitialized};
use crate::machine::counter::{Log, Record};
use crate::machine::data::{Input, Phase, Tally};

/// Returns a machine in `Idle` and its log.
fn idle() -> (StateMachine<Tally>, Log) {
    let log = Log::default();
    let tally = Tally {
        log: Rc::clone(&log),
    };
    let machine = Uninitialized::new(tally).init(&mut ());

    (machine, log)
}

/// Returns a machine in `Counting` with a counter that starts at `value`, and
/// its log. The log is empty.
fn counting(value: u32) -> (StateMachine<Tally>, Log) {
    let (mut machine, log) = idle();
    let started = machine.handle(Input::Start(value), &mut ());

    assert!(matches!(started, Ok(Response::Transitioned)), "{started:?}");

    log.borrow_mut().clear();

    (machine, log)
}

/// Returns the value of the counter of the active state.
fn counter_value(machine: &StateMachine<Tally>) -> Option<u32> {
    match machine.state() {
        Some(Phase::Counting(counter)) => Some(counter.value),
        Some(Phase::Idle) | None => None,
    }
}

// MARK: Visibility of the data

// sotu[verify state.data+2]
// uml[verify sm.entry.membership-before-behaviors]
#[test]
fn data_of_the_target_is_visible_to_the_entry_behavior_and_the_completion_function() {
    let (mut machine, log) = idle();

    let response = machine.handle(Input::Start(5), &mut ());

    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    assert_eq!(*log.borrow(), vec![Record::Entry(5), Record::Completion(5)]);
    assert_eq!(counter_value(&machine), Some(5));
}

// MARK: Drop of the data

// sotu[verify state.data+2]
// uml[verify sm.entry.left-after-exit-behavior]
#[test]
fn data_is_dropped_after_the_exit_behavior_and_before_the_effect() {
    let (mut machine, log) = counting(3);

    let response = machine.handle(Input::Stop, &mut ());

    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    assert_eq!(
        *log.borrow(),
        vec![
            Record::Event(3),
            Record::Exit(3),
            Record::Dropped(3),
            Record::Effect,
        ]
    );
    assert!(matches!(machine.state(), Some(Phase::Idle)));
}
