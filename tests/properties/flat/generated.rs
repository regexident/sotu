//! The `flat` fixture as a machine that `#[state_machine]` generates.

use sotu::prelude::*;

use super::description::description;
use super::{Effect, Exit, GO, HALT, HOLD, LEAVE, PING, STOP};
use crate::harness::{Fault, GUARD_A, GUARD_B, GUARD_C, Input, Log, Slot};
use crate::model::{Call, Description, Name};
use crate::subject::Fixture;

/// Writes the module `$module` with the machine.
macro_rules! flat {
    ($module:ident) => {
        pub mod $module {
            use super::*;

            /// The machine. It holds no data of its own.
            pub struct Cycle;

            #[state_machine(
                                        initial = Target::from(State::Idle).with(Effect::Boot),
                                        event = input: Input,
                                        context = log: Log,
                                        effect = Effect,
                                        error = Fault,
                                        exit_point = Exit,
                                    )]
            impl Cycle {
                #[state(entry = enter_idle, exit = leave_idle)]
                fn idle(input: &Input, log: &mut Log) -> Result<Outcome<Self>, Fault> {
                    log.simple(Call::event("Idle"))?;

                    Ok(match input.kind {
                        GO => Transition(
                            Target::from(State::Run {
                                slot: Slot::new("Run", input.bits),
                            })
                            .with(Effect::Start),
                        ),
                        PING => Handled,
                        HOLD => Defer,
                        STOP => Transition(Target::from(State::Over)),
                        HALT => Transition(Target::terminate().with(Effect::Halt)),
                        LEAVE => Transition(Target::exit(Exit::Left).with(Effect::Leave)),
                        _ => Unhandled,
                    })
                }

                #[state(entry = enter_run, exit = leave_run, completion = complete_run)]
                fn run(
                    input: &Input,
                    log: &mut Log,
                    slot: &mut Slot,
                ) -> Result<Outcome<Self>, Fault> {
                    log.simple(Call::event("Run").with_data(slot.value))?;

                    Ok(match input.kind {
                        GO if input.bits & GUARD_A != 0 => {
                            slot.value += 1;

                            Handled
                        }
                        GO => Transition(
                            Target::from(State::Run {
                                slot: Slot::new("Run", input.bits),
                            })
                            .with(Effect::Restart),
                        ),
                        PING => Transition(Target::from(State::Idle).with(Effect::Stop)),
                        STOP => Transition(Target::from(State::Wait)),
                        HALT => Transition(Target::exit(Exit::Left)),
                        _ => Unhandled,
                    })
                }

                #[state(entry = enter_wait, exit = leave_wait, completion = complete_wait)]
                fn wait(input: &Input, log: &mut Log) -> Result<Outcome<Self>, Fault> {
                    log.simple(Call::event("Wait"))?;

                    Ok(match input.kind {
                        GO => Transition(Target::from(State::Idle).with(Effect::Wake)),
                        PING => Handled,
                        _ => Unhandled,
                    })
                }

                #[final_state]
                fn over() {}

                fn enter_idle(log: &mut Log) -> Result<(), Fault> {
                    log.simple(Call::entry("Idle"))
                }

                fn leave_idle(log: &mut Log) -> Result<(), Fault> {
                    log.simple(Call::exit("Idle"))
                }

                fn enter_run(log: &mut Log, slot: &mut Slot) -> Result<(), Fault> {
                    slot.enter();

                    log.simple(Call::entry("Run").with_data(slot.value))
                }

                fn leave_run(log: &mut Log, slot: &Slot) -> Result<(), Fault> {
                    log.simple(Call::exit("Run").with_data(slot.value))
                }

                fn complete_run(log: &mut Log, slot: &mut Slot) -> Result<Outcome<Self>, Fault> {
                    log.simple(Call::completion("Run").with_data(slot.value))?;

                    if log.event.bits & GUARD_B == 0 {
                        return Ok(Unhandled);
                    }

                    slot.value += 2;

                    Ok(Transition(
                        Target::from(State::Wait).with(Effect::Completed),
                    ))
                }

                fn enter_wait(log: &mut Log) -> Result<(), Fault> {
                    log.simple(Call::entry("Wait"))
                }

                fn leave_wait(log: &mut Log) -> Result<(), Fault> {
                    log.simple(Call::exit("Wait"))
                }

                fn complete_wait(log: &mut Log) -> Result<Outcome<Self>, Fault> {
                    log.simple(Call::completion("Wait"))?;

                    match log.event.kind == GO && log.event.bits & GUARD_C != 0 {
                        true => Ok(Transition(Target::from(State::Idle).with(Effect::Wake))),
                        false => Ok(Unhandled),
                    }
                }

                #[effect]
                fn apply(effect: Effect, log: &mut Log) -> Result<(), Fault> {
                    log.simple(Call::effect(effect.name()))
                }
            }

            impl Fixture for Cycle {
                const KINDS: u32 = 6;

                fn new() -> Self {
                    Self
                }

                fn description() -> Description {
                    description()
                }

                fn leaf(state: &State) -> (Name, Option<u32>) {
                    match state {
                        State::Idle => ("Idle", None),
                        State::Run { slot } => ("Run", Some(slot.value)),
                        State::Wait => ("Wait", None),
                        State::Over => ("Over", None),
                    }
                }

                fn state(leaf: Name, data: Option<u32>) -> State {
                    match (leaf, data) {
                        ("Idle", None) => State::Idle,
                        ("Run", Some(value)) => State::Run {
                            slot: Slot::entered("Run", value),
                        },
                        ("Wait", None) => State::Wait,
                        ("Over", None) => State::Over,
                        _ => panic!("the fixture has no state `{leaf}` with the data {data:?}"),
                    }
                }

                fn exit_point(exit_point: &Exit) -> Name {
                    match exit_point {
                        Exit::Left => "Left",
                    }
                }
            }
        }
    };
}

flat!(blocking);
