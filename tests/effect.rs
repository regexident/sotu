//! Tests of the key `effect` and the function with `#[effect]`.
//!
//! The effect function runs at the point of a transition where UML runs the
//! effect: after the exit behaviors of the states that the transition leaves and
//! before the entry behaviors of the states that it enters.

#![cfg(feature = "macros")]
#![deny(warnings, missing_docs, clippy::all)]

use sotu::prelude::*;

/// The events of the toaster.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
enum Command {
    /// Starts toasting at the given heat, with an effect.
    Toast(u8),
    /// Starts toasting without an effect.
    Pop,
    /// Stops toasting.
    Stop,
}

/// The effects that a transition of the toaster carries.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
enum Heating {
    Preheat(u8),
    Cool,
}

/// One call of a function of the toaster.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
enum Call {
    IdleExit,
    Effect(Heating),
    ToastingEntry,
    ToastingExit,
}

/// A machine that logs its calls and has an effect type of its own.
struct Toaster {
    log: Vec<Call>,
}

#[state_machine(initial = State::Idle, event = command: Command, effect = Heating)]
impl Toaster {
    #[state(exit = idle_exit)]
    fn idle(command: &Command) -> Outcome<Self> {
        match command {
            Command::Toast(heat) => {
                Transition(State::Toasting.into()).with(Heating::Preheat(*heat))
            }
            Command::Pop => Transition(State::Toasting.into()),
            Command::Stop => Unhandled,
        }
    }

    #[state(entry = toasting_entry, exit = toasting_exit)]
    fn toasting(command: &Command) -> Outcome<Self> {
        match command {
            Command::Stop => Transition(State::Idle.into()).with(Heating::Cool),
            Command::Toast(_) | Command::Pop => Handled,
        }
    }

    fn idle_exit(&mut self) {
        self.log.push(Call::IdleExit);
    }

    fn toasting_entry(&mut self) {
        self.log.push(Call::ToastingEntry);
    }

    fn toasting_exit(&mut self) {
        self.log.push(Call::ToastingExit);
    }

    #[effect]
    fn apply(&mut self, heating: Heating) {
        self.log.push(Call::Effect(heating));
    }
}

fn toaster() -> sotu::blocking::StateMachine<Toaster> {
    Toaster { log: Vec::new() }.state_machine().init(&mut ())
}

#[test]
fn effect_function_runs_between_the_exit_and_the_entry_behavior_with_the_attached_effect() {
    let mut machine = toaster();

    let _ = machine
        .handle(Command::Toast(7), &mut ())
        .expect("the toaster cannot fail");

    assert_eq!(
        machine.log,
        [
            Call::IdleExit,
            Call::Effect(Heating::Preheat(7)),
            Call::ToastingEntry,
        ]
    );
}

#[test]
fn each_transition_passes_its_own_effect_to_the_function() {
    let mut machine = toaster();

    for command in [Command::Toast(3), Command::Stop, Command::Toast(9)] {
        let _ = machine
            .handle(command, &mut ())
            .expect("the toaster cannot fail");
    }

    assert_eq!(
        machine.log,
        [
            Call::IdleExit,
            Call::Effect(Heating::Preheat(3)),
            Call::ToastingEntry,
            Call::ToastingExit,
            Call::Effect(Heating::Cool),
            Call::IdleExit,
            Call::Effect(Heating::Preheat(9)),
            Call::ToastingEntry,
        ]
    );
}

#[test]
fn transition_without_an_effect_does_not_call_the_effect_function() {
    let mut machine = toaster();

    let _ = machine
        .handle(Command::Pop, &mut ())
        .expect("the toaster cannot fail");

    assert_eq!(machine.log, [Call::IdleExit, Call::ToastingEntry]);
}

// MARK: Context and a function that fails

mod fallible {
    use super::*;

    /// The buffer that the effect function writes to.
    pub struct Buffer<'ctx, 'data: 'ctx> {
        pub lines: &'ctx mut Vec<&'data str>,
    }

    /// The effect of the oven.
    #[derive(Copy, Clone, Eq, PartialEq, Debug)]
    pub enum Bake {
        Hot,
        Burn,
    }

    /// The error of the oven.
    #[derive(Copy, Clone, Eq, PartialEq, Debug)]
    pub struct Fire;

    /// The machine with an effect function that takes the context and can fail.
    pub struct Oven;

    #[state_machine(
        initial = State::Off,
        event = request: Bake,
        context = buffer: Buffer<'ctx, 'data>,
        effect = Bake,
        error = Fire,
    )]
    impl Oven {
        #[state]
        fn off(request: &Bake) -> Outcome<Self> {
            Transition(State::On.into()).with(*request)
        }

        #[state]
        fn on() -> Outcome<Self> {
            Handled
        }

        #[effect]
        fn apply(buffer: &mut Buffer<'_, '_>, bake: Bake) -> Result<(), Fire> {
            match bake {
                Bake::Hot => {
                    buffer.lines.push("hot");

                    Ok(())
                }
                Bake::Burn => Err(Fire),
            }
        }
    }
}

#[test]
fn effect_function_receives_the_context_and_its_error_comes_back_as_an_execution_failure() {
    use fallible::{Bake, Buffer, Fire, Oven, State};

    let mut lines = Vec::new();
    let mut buffer = Buffer { lines: &mut lines };
    let Ok(mut machine) = Oven.state_machine().try_init(&mut buffer) else {
        panic!("the initial state has no function that fails");
    };

    let _ = machine
        .handle(Bake::Hot, &mut buffer)
        .expect("the hot effect does not fail");

    assert!(matches!(machine.state(), Some(State::On)));

    machine
        .try_reset(&mut buffer)
        .expect("a reset starts the oven again");

    let failure = machine
        .handle(Bake::Burn, &mut buffer)
        .expect_err("the burn effect fails");
    let Failure::Execution(failed) = failure else {
        panic!("a failing effect function is an execution failure");
    };

    assert_eq!((failed.error, failed.recovered), (Fire, false));
    assert!(machine.is_poisoned());
    assert_eq!(lines, ["hot"]);
}
