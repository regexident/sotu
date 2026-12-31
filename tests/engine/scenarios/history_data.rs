//! Tests of the data of a simple state in the history of a composite state.
//!
//! The machine of these tests is in [`crate::machine::history_data`].

use std::rc::Rc;
use std::vec;

use sotu::Response;

use super::{StateMachine, Uninitialized};
use crate::machine::counter::{Log, Record};
use crate::machine::history_data::{Input, Ledger, Phase};

/// Returns a machine in `Idle` and its log. The exit behavior of `Counting`
/// adds `exit_adds` to the counter.
fn idle(exit_adds: u32) -> (StateMachine<Ledger>, Log) {
    let log = Log::default();
    let ledger = Ledger {
        log: Rc::clone(&log),
        exit_adds,
        again: None,
        ends: false,
    };
    let machine = Uninitialized::new(ledger).init(&mut ());

    (machine, log)
}

/// Sends `input` and asserts that a transition fired.
fn transition(machine: &mut StateMachine<Ledger>, input: Input) {
    let response = machine.handle(input, &mut ());

    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
}

/// Sends `input` and asserts that an internal transition fired.
fn internal(machine: &mut StateMachine<Ledger>, input: Input) {
    let response = machine.handle(input, &mut ());

    assert!(matches!(response, Ok(Response::Consumed)), "{response:?}");
}

/// Returns the value of the counter of the active state.
fn counter_value(machine: &StateMachine<Ledger>) -> Option<u32> {
    match machine.state() {
        Some(Phase::Counting(counter)) => Some(counter.value),
        Some(Phase::Idle | Phase::Resting) | None => None,
    }
}

// sotu[verify state.data+1]
#[test]
fn history_restores_the_data_of_the_state_that_exited_and_the_entry_behavior_sees_it() {
    let (mut machine, log) = idle(0);
    transition(&mut machine, Input::Start(5));
    internal(&mut machine, Input::Increment);
    internal(&mut machine, Input::Increment);
    log.borrow_mut().clear();

    transition(&mut machine, Input::Stop);

    // The exit of the state drops the data of the state. The record holds a
    // copy, which stays alive.
    assert_eq!(
        *log.borrow(),
        vec![Record::Event(7), Record::Exit(7), Record::Dropped(7)]
    );
    assert_eq!(counter_value(&machine), None);
    log.borrow_mut().clear();

    transition(&mut machine, Input::Resume);

    assert_eq!(*log.borrow(), vec![Record::Entry(7)]);
    assert_eq!(counter_value(&machine), Some(7));
}

// sotu[verify state.data+1]
// sotu[verify history.record+4]
#[test]
fn the_record_holds_the_data_as_the_exit_behavior_left_it() {
    // The exit behavior adds 10 to the data, so the record shows whether the
    // engine made it before or after this exit behavior.
    let (mut machine, log) = idle(10);
    transition(&mut machine, Input::Start(5));
    transition(&mut machine, Input::Stop);
    log.borrow_mut().clear();

    transition(&mut machine, Input::Resume);

    assert_eq!(*log.borrow(), vec![Record::Entry(15)]);
    assert_eq!(counter_value(&machine), Some(15));
}

// sotu[verify history.record+4]
#[test]
fn a_change_of_restored_data_reaches_the_record_only_at_the_next_exit() {
    let (mut machine, log) = idle(0);
    transition(&mut machine, Input::Start(5));
    transition(&mut machine, Input::Stop);
    transition(&mut machine, Input::Resume);
    internal(&mut machine, Input::Increment);
    log.borrow_mut().clear();

    transition(&mut machine, Input::Stop);

    // The record kept the older value while the active data changed. The new
    // record replaces it, and only then the older copy drops.
    assert_eq!(
        *log.borrow(),
        vec![
            Record::Event(6),
            Record::Exit(6),
            Record::Dropped(5),
            Record::Dropped(6),
        ]
    );
    log.borrow_mut().clear();

    transition(&mut machine, Input::Resume);

    assert_eq!(*log.borrow(), vec![Record::Entry(6)]);
    assert_eq!(counter_value(&machine), Some(6));
}

// sotu[verify state.data+1]
#[test]
fn the_data_of_a_leaf_that_goes_to_a_choice_drops_before_the_entry_of_the_next_leaf() {
    let (mut machine, log) = idle(0);
    transition(&mut machine, Input::Start(5));
    machine.again = Some(6);
    log.borrow_mut().clear();

    // The choice can end the transition at a vertex that keeps the leaf, so
    // the leaf keeps its data until the transition enters its next leaf.
    transition(&mut machine, Input::Through);

    assert_eq!(
        *log.borrow(),
        vec![
            Record::Event(5),
            Record::Exit(5),
            Record::Choice,
            Record::Dropped(5),
            Record::Entry(6),
        ]
    );
    assert_eq!(counter_value(&machine), Some(6));
}

// sotu[verify state.data+1]
#[test]
fn the_data_of_a_leaf_that_goes_to_a_choice_drops_at_the_end_of_a_transition_that_terminates() {
    let (mut machine, log) = idle(0);
    transition(&mut machine, Input::Start(5));
    machine.again = Some(6);
    transition(&mut machine, Input::Through);
    machine.ends = true;
    log.borrow_mut().clear();

    // A choice that ends the machine gives no next leaf, so the data lives
    // until the transition ends. The record drops after it.

    let response = machine.handle(Input::Through, &mut ());

    assert!(matches!(response, Ok(Response::Terminated)), "{response:?}");
    assert_eq!(
        *log.borrow(),
        vec![
            Record::Event(6),
            Record::Exit(6),
            // The record of this step replaces the record of the step before.
            Record::Dropped(5),
            Record::Choice,
            Record::Dropped(6),
            Record::Dropped(6),
        ]
    );
}

// sotu[verify state.data+1]
#[test]
fn history_restores_the_data_of_a_leaf_that_a_choice_followed() {
    let (mut machine, log) = idle(0);
    transition(&mut machine, Input::Start(5));
    log.borrow_mut().clear();

    transition(&mut machine, Input::Through);

    assert_eq!(
        *log.borrow(),
        vec![
            Record::Event(5),
            Record::Exit(5),
            Record::Choice,
            Record::Dropped(5),
        ]
    );
    log.borrow_mut().clear();

    // The record holds its own copy of the data.
    transition(&mut machine, Input::Resume);

    assert_eq!(*log.borrow(), vec![Record::Entry(5)]);
    assert_eq!(counter_value(&machine), Some(5));
}

// sotu[verify state.data+1]
// sotu[verify lifecycle.end]
#[test]
fn reset_and_the_end_of_a_run_drop_the_data_of_the_record() {
    let (mut machine, log) = idle(0);
    transition(&mut machine, Input::Start(5));
    transition(&mut machine, Input::Stop);
    log.borrow_mut().clear();

    machine.reset(&mut ());

    assert_eq!(*log.borrow(), vec![Record::Dropped(5)]);
    log.borrow_mut().clear();

    transition(&mut machine, Input::Resume);

    assert_eq!(*log.borrow(), vec![]);
    assert!(matches!(machine.state(), Some(Phase::Resting)));

    // The choice ends the machine, which drops the leaf that the transition
    // keeps and then the record. Both have the data that the exit behavior
    // left.
    let (mut machine, log) = idle(10);
    transition(&mut machine, Input::Start(5));
    machine.ends = true;
    log.borrow_mut().clear();

    let response = machine.handle(Input::Through, &mut ());

    assert!(matches!(response, Ok(Response::Terminated)), "{response:?}");
    assert_eq!(
        *log.borrow(),
        vec![
            Record::Event(5),
            Record::Exit(5),
            Record::Choice,
            Record::Dropped(15),
            Record::Dropped(15),
        ]
    );
}
