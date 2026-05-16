//! Tests of the key `recovery`.
//!
//! The pump has one fallible and one infallible entry behavior. A failure of
//! the fallible one sends the machine to the target that its recovery function
//! returns.

#![cfg(feature = "macros")]
#![deny(warnings, missing_docs, clippy::all)]

use sotu::blocking::StateMachine;
use sotu::prelude::*;

/// The events of the pump.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
enum Command {
    Prime,
    Idle,
}

/// The error of an entry behavior of the pump.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
struct Blocked(u8);

/// The error of the machine.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
enum PumpError {
    Blocked(u8),
}

impl From<Blocked> for PumpError {
    fn from(Blocked(pipe): Blocked) -> Self {
        Self::Blocked(pipe)
    }
}

/// A machine that keeps a log of its calls and the last error that it
/// recovered from.
struct Pump {
    log: Vec<&'static str>,
    recovered_from: Option<PumpError>,
}

#[state_machine(
    initial = State::Idle,
    event = command: Command,
    error = PumpError,
    recovery = recover,
)]
impl Pump {
    #[state(entry = idle_entry, exit = idle_exit)]
    fn idle(command: &Command) -> Outcome<Self> {
        match command {
            Command::Prime => Transition(State::Flaky.into()),
            Command::Idle => Handled,
        }
    }

    #[state(entry = flaky_entry, exit = flaky_exit)]
    fn flaky(command: &Command) -> Outcome<Self> {
        match command {
            Command::Idle => Transition(State::Safe.into()),
            Command::Prime => Handled,
        }
    }

    #[state(entry = safe_entry, exit = safe_exit)]
    fn safe(command: &Command) -> Outcome<Self> {
        match command {
            Command::Idle => Transition(State::Idle.into()),
            Command::Prime => Handled,
        }
    }

    fn idle_entry(&mut self) {
        self.log.push("idle entry");
    }

    fn idle_exit(&mut self) {
        self.log.push("idle exit");
    }

    fn flaky_entry(&mut self) -> Result<(), Blocked> {
        self.log.push("flaky entry");

        Err(Blocked(4))
    }

    fn flaky_exit(&mut self) {
        self.log.push("flaky exit");
    }

    fn safe_entry(&mut self) {
        self.log.push("safe entry");
    }

    fn safe_exit(&mut self) {
        self.log.push("safe exit");
    }

    fn recover(&mut self, error: &PumpError) -> Target<Self> {
        self.log.push("recover");
        self.recovered_from = Some(*error);

        State::Safe.into()
    }
}

fn pump() -> StateMachine<Pump> {
    let machine = Pump {
        log: Vec::new(),
        recovered_from: None,
    }
    .state_machine()
    .try_init(&mut ());
    let Ok(machine) = machine else {
        panic!("the initial state of the pump has no function that fails");
    };

    machine
}

fn name(machine: &StateMachine<Pump>) -> &'static str {
    match machine.state() {
        Some(State::Idle) => "Idle",
        Some(State::Flaky) => "Flaky",
        Some(State::Safe) => "Safe",
        None => "None",
    }
}

// sotu[verify error.recovery]
#[test]
fn failing_entry_behavior_sends_the_machine_to_the_recovery_target_and_reports_the_error() {
    let mut machine = pump();

    let failure = machine
        .handle(Command::Prime, &mut ())
        .expect_err("the entry behavior of the flaky state fails");
    let Failure::Execution(failed) = failure else {
        panic!("a failing entry behavior is an execution failure");
    };

    // The caller receives the error, and the machine is active in the target.
    assert_eq!(
        (failed.error, failed.recovered),
        (PumpError::Blocked(4), true)
    );
    assert_eq!(name(&machine), "Safe");
    assert!(!machine.is_poisoned());
    // The recovery function saw the converted error. The flaky state was never
    // fully entered, so no exit behavior of it runs, and the target is entered
    // as the new configuration.
    assert_eq!(machine.recovered_from, Some(PumpError::Blocked(4)));
    assert_eq!(
        machine.log,
        [
            "idle entry",
            "idle exit",
            "flaky entry",
            "recover",
            "safe entry",
        ]
    );
}

#[test]
fn recovered_machine_handles_the_next_event_in_the_recovery_target() {
    let mut machine = pump();

    machine
        .handle(Command::Prime, &mut ())
        .expect_err("the entry behavior of the flaky state fails");

    let response = machine.handle(Command::Idle, &mut ());

    assert!(matches!(response, Ok(Response::Transitioned)));
    assert_eq!(name(&machine), "Idle");
    assert_eq!(machine.log[5..], ["safe exit", "idle entry"]);
}
