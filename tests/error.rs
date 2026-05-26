//! Tests of the key `error` and of the functions that return a `Result`.
//!
//! The functions of the machines in this file fail with an error of their own
//! type. The machine has another error type, and the engine receives the
//! converted error.

#![cfg(feature = "macros")]
#![deny(warnings, missing_docs, clippy::all)]

use sotu::blocking::StateMachine;
use sotu::prelude::*;

/// The events of the kiln. `Heat` carries the target temperature.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
enum Command {
    Heat(u8),
    Cool,
}

/// The error of the functions of the kiln.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
struct Overheat(u8);

/// The error of the machine, which each `Overheat` converts into.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
enum KilnError {
    TooHot(u8),
}

impl From<Overheat> for KilnError {
    fn from(Overheat(degrees): Overheat) -> Self {
        Self::TooHot(degrees)
    }
}

/// A machine with fallible and infallible functions of each kind.
struct Kiln {
    warmups: u32,
    stuck: bool,
}

#[state_machine(
    initial = State::Cold,
    error = KilnError,
    event = command: Command,
    effect = u8,
)]
impl Kiln {
    #[state]
    fn cold(command: &Command) -> Result<Outcome<Self>, Overheat> {
        match *command {
            Command::Heat(0) => Ok(Handled),
            Command::Heat(1) => Ok(Transition(State::Warm.into())),
            Command::Heat(2) => Ok(Transition(State::Fragile.into())),
            Command::Heat(3) => Ok(Transition(State::Settle.into())),
            Command::Heat(4) => Ok(Transition(State::Warm.into()).with(60)),
            Command::Heat(degrees) => {
                Self::limit(degrees)?;

                Ok(Handled)
            }
            Command::Cool => Ok(Unhandled),
        }
    }

    fn limit(degrees: u8) -> Result<u8, Overheat> {
        if degrees > 8 {
            Err(Overheat(degrees))
        } else {
            Ok(degrees)
        }
    }

    #[state(entry = warm_up, exit = cool_down)]
    fn warm(command: &Command) -> Outcome<Self> {
        match command {
            Command::Cool => Transition(State::Cold.into()),
            Command::Heat(_) => Handled,
        }
    }

    #[state(entry = crack)]
    fn fragile() -> Outcome<Self> {
        Handled
    }

    #[state(completion = check)]
    fn settle() -> Outcome<Self> {
        Handled
    }

    fn warm_up(&mut self) {
        self.warmups += 1;
    }

    fn cool_down(&self) -> Result<(), Overheat> {
        if self.stuck {
            Err(Overheat(50))
        } else {
            Ok(())
        }
    }

    #[effect]
    fn blow(&mut self, degrees: u8) -> Result<(), Overheat> {
        if degrees > 50 {
            Err(Overheat(degrees))
        } else {
            Ok(())
        }
    }

    fn crack() -> Result<(), Overheat> {
        Err(Overheat(100))
    }

    fn check() -> Result<Outcome<Self>, Overheat> {
        Err(Overheat(7))
    }
}

fn kiln(stuck: bool) -> StateMachine<Kiln> {
    // A machine with an error type has `try_init` and no `init`.
    let Ok(machine) = Kiln { warmups: 0, stuck }.state_machine().try_init(&mut ()) else {
        panic!("the initial state of the kiln has no function that fails");
    };

    machine
}

/// Returns the name of the state of `machine`.
fn name(machine: &StateMachine<Kiln>) -> &'static str {
    match machine.state() {
        Some(State::Cold) => "Cold",
        Some(State::Warm) => "Warm",
        Some(State::Fragile) => "Fragile",
        Some(State::Settle) => "Settle",
        None => "None",
    }
}

// The tests below that carry `sotu[verify error.type]` show the conversion for
// each kind of function that a flat machine has: the handler, the entry and the
// exit behavior, the completion function and the effect function.
// sotu[verify error.type]
#[test]
fn handler_error_converts_and_comes_back_with_the_event_and_an_unchanged_state() {
    let mut machine = kiln(false);

    let failure = machine
        .handle(Command::Heat(9), &mut ())
        .expect_err("the handler fails for this temperature");
    let Failure::Selection { error, event } = failure else {
        panic!("a failing handler is a selection failure");
    };

    assert_eq!((error, event), (KilnError::TooHot(9), Command::Heat(9)));
    assert_eq!(name(&machine), "Cold");
    assert!(!machine.is_poisoned());

    let response = machine.handle(Command::Heat(1), &mut ());

    assert!(matches!(response, Ok(Response::Transitioned)));
    assert_eq!(name(&machine), "Warm");
}

#[test]
fn infallible_and_fallible_functions_of_one_machine_work_side_by_side() {
    let mut machine = kiln(false);

    let _ = machine
        .handle(Command::Heat(1), &mut ())
        .expect("entering the warm state cannot fail");
    let _ = machine
        .handle(Command::Cool, &mut ())
        .expect("a kiln that is not stuck cools without a failure");

    assert_eq!(machine.warmups, 1);
    assert_eq!(name(&machine), "Cold");
}

// sotu[verify error.type]
#[test]
fn entry_error_converts_and_poisons_the_machine_without_recovery() {
    let mut machine = kiln(false);

    let failure = machine
        .handle(Command::Heat(2), &mut ())
        .expect_err("the entry behavior of the fragile state fails");
    let Failure::Execution(failed) = failure else {
        panic!("a failing entry behavior is an execution failure");
    };

    assert_eq!(
        (failed.error, failed.recovered),
        (KilnError::TooHot(100), false)
    );
    assert!(machine.is_poisoned());
    assert_eq!(name(&machine), "None");
}

// sotu[verify error.type]
#[test]
fn exit_error_converts_and_poisons_the_machine_without_recovery() {
    let mut machine = kiln(true);

    let _ = machine
        .handle(Command::Heat(1), &mut ())
        .expect("entering the warm state cannot fail");

    let failure = machine
        .handle(Command::Cool, &mut ())
        .expect_err("the exit behavior of the warm state fails");
    let Failure::Execution(failed) = failure else {
        panic!("a failing exit behavior is an execution failure");
    };

    assert_eq!(
        (failed.error, failed.recovered),
        (KilnError::TooHot(50), false)
    );
    assert!(machine.is_poisoned());
}

// sotu[verify error.type]
#[test]
fn effect_error_converts_and_poisons_the_machine_without_recovery() {
    let mut machine = kiln(false);

    let failure = machine
        .handle(Command::Heat(4), &mut ())
        .expect_err("the effect function fails for the effect that this transition carries");
    let Failure::Execution(failed) = failure else {
        panic!("a failing effect function is an execution failure");
    };

    assert_eq!(
        (failed.error, failed.recovered),
        (KilnError::TooHot(60), false)
    );
    assert!(machine.is_poisoned());
    // The effect runs before the entry behavior, so the entry behavior of the
    // target did not run.
    assert_eq!(machine.warmups, 0);
}

// sotu[verify error.type]
#[test]
fn completion_error_converts_and_keeps_the_machine_in_the_entered_state() {
    let mut machine = kiln(false);

    let failure = machine
        .handle(Command::Heat(3), &mut ())
        .expect_err("the completion function of the settle state fails");
    let Failure::Completion { error } = failure else {
        panic!("a failing completion function is a completion failure");
    };

    assert_eq!(error, KilnError::TooHot(7));
    assert_eq!(name(&machine), "Settle");
    assert!(!machine.is_poisoned());
}
