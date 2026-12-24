//! Tests of the data of a simple state in the history of a composite state.
//!
//! The machine of these tests is in [`crate::machine::history_data`].

use std::rc::Rc;
use std::vec;

use sotu::blocking::Behavior;
use sotu::{Never, Outcome, Response, Target};

use super::{StateMachine, Uninitialized};
use crate::machine::history_data::{Counter, Input, Leave, Ledger, Log, Phase, Record, Shelf};

impl Behavior for Ledger {
    fn state_event(
        &mut self,
        state: &mut Phase,
        event: &Input,
        _context: &mut (),
    ) -> Result<Outcome<Self>, Never> {
        let outcome = match (state, *event) {
            (Phase::Idle, Input::Start(value)) => Outcome::Transition(Target::state(
                Phase::Counting(Counter::new(value, &self.log)),
            )),
            (Phase::Idle, Input::Resume) => Outcome::Transition(Target::history(Shelf)),
            (Phase::Counting(counter), event) => {
                self.log.borrow_mut().push(Record::Event(counter.value));

                match event {
                    Input::Increment => {
                        counter.value += 1;

                        Outcome::Handled
                    }
                    Input::Stop => Outcome::Transition(Target::state(Phase::Idle)),
                    Input::Through => Outcome::Transition(Target::choice(Leave)),
                    Input::Start(_) | Input::Resume => Outcome::Unhandled,
                }
            }
            (Phase::Idle | Phase::Resting, _) => Outcome::Unhandled,
        };

        Ok(outcome)
    }

    fn composite_event(
        &mut self,
        _composite: Shelf,
        _event: &Input,
        _context: &mut (),
    ) -> Result<Outcome<Self>, Never> {
        Ok(Outcome::Unhandled)
    }

    fn state_entry(&mut self, state: &mut Phase, _context: &mut ()) -> Result<(), Never> {
        if let Phase::Counting(counter) = state {
            self.log.borrow_mut().push(Record::Entry(counter.value));
        }

        Ok(())
    }

    fn state_exit(&mut self, state: &mut Phase, _context: &mut ()) -> Result<(), Never> {
        if let Phase::Counting(counter) = state {
            self.log.borrow_mut().push(Record::Exit(counter.value));
            counter.value += self.exit_adds;
        }

        Ok(())
    }

    fn effect(&mut self, effect: Never, _context: &mut ()) -> Result<(), Never> {
        match effect {}
    }

    fn choice(&mut self, _choice: Leave, _context: &mut ()) -> Result<Target<Self>, Never> {
        self.log.borrow_mut().push(Record::Choice);

        Ok(Target::state(Phase::Idle))
    }
}

/// Returns a machine in `Idle` and its log. The exit behavior of `Counting`
/// adds `exit_adds` to the counter.
fn idle(exit_adds: u32) -> (StateMachine<Ledger>, Log) {
    let log = Log::default();
    let ledger = Ledger {
        log: Rc::clone(&log),
        exit_adds,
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

// sotu[verify state.data]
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

// sotu[verify state.data]
// sotu[verify history.record]
#[test]
fn the_record_holds_the_data_as_it_was_before_the_exit_behavior() {
    // The exit behavior adds 10 to the data, so the record shows whether the
    // engine made it before or after this exit behavior.
    let (mut machine, log) = idle(10);
    transition(&mut machine, Input::Start(5));
    transition(&mut machine, Input::Stop);
    log.borrow_mut().clear();

    transition(&mut machine, Input::Resume);

    assert_eq!(*log.borrow(), vec![Record::Entry(5)]);
    assert_eq!(counter_value(&machine), Some(5));
}

// sotu[verify state.data]
#[test]
fn the_data_of_a_leaf_that_goes_to_a_choice_drops_before_the_choice_function_runs() {
    let (mut machine, log) = idle(0);
    transition(&mut machine, Input::Start(5));
    log.borrow_mut().clear();

    // `Shelf` has history and stays active until the choice function has
    // returned. The record made at the start of the step holds its own copy of
    // the data, so the leaf drops right after its exit behavior.
    transition(&mut machine, Input::Through);

    assert_eq!(
        *log.borrow(),
        vec![
            Record::Event(5),
            Record::Exit(5),
            Record::Dropped(5),
            Record::Choice,
        ]
    );
    log.borrow_mut().clear();

    transition(&mut machine, Input::Resume);

    assert_eq!(*log.borrow(), vec![Record::Entry(5)]);
    assert_eq!(counter_value(&machine), Some(5));
}

// sotu[verify state.data]
#[test]
fn reset_drops_the_data_of_the_record_and_the_next_history_target_enters_by_default() {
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
}
