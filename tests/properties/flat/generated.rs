//! The `flat` fixture as machines that `#[state_machine]` generates, one for
//! each engine.
//!
//! A macro writes the code once for both, so that the machines cannot drift
//! apart. No function of the blocking machine is `async`. Every function of the
//! awaitable machine except the function of the final state is an `async fn`.
//! Each call of these functions writes its entry to the trace, then suspends as
//! often as the step asks, and then fails if the step selects the call.

use sotu::prelude::*;

use super::description::description;
use super::{Effect, Exit, GO, HALT, HOLD, LEAVE, PING, STOP};
use crate::harness::{
    Fault, GUARD_A, GUARD_B, GUARD_C, Input, Log, Slot, awaitable_log, blocking_log,
};
use crate::model::{Call, Description, Name};
use crate::subject::Fixture;

/// Writes the module `$module` with the machine of one engine.
/// `$asynchronous` stands before each function that the engine calls, and
/// `$log_call` writes the calls of these functions to the trace.
macro_rules! flat {
    ($module:ident, [$($asynchronous:ident)?], $log_call:ident) => {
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
                $($asynchronous)? fn idle(
                    input: &Input,
                    log: &mut Log,
                ) -> Result<Outcome<Self>, Fault> {
                    $log_call!(log.simple(Call::event("Idle")))?;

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
                $($asynchronous)? fn run(
                    input: &Input,
                    log: &mut Log,
                    slot: &mut Slot,
                ) -> Result<Outcome<Self>, Fault> {
                    $log_call!(log.simple(Call::event("Run").with_data(slot.value)))?;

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
                $($asynchronous)? fn wait(
                    input: &Input,
                    log: &mut Log,
                ) -> Result<Outcome<Self>, Fault> {
                    $log_call!(log.simple(Call::event("Wait")))?;

                    Ok(match input.kind {
                        GO => Transition(Target::from(State::Idle).with(Effect::Wake)),
                        PING => Handled,
                        _ => Unhandled,
                    })
                }

                #[final_state]
                fn over() {}

                $($asynchronous)? fn enter_idle(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.simple(Call::entry("Idle")))
                }

                $($asynchronous)? fn leave_idle(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.simple(Call::exit("Idle")))
                }

                $($asynchronous)? fn enter_run(
                    log: &mut Log,
                    slot: &mut Slot,
                ) -> Result<(), Fault> {
                    slot.enter();

                    $log_call!(log.simple(Call::entry("Run").with_data(slot.value)))
                }

                $($asynchronous)? fn leave_run(log: &mut Log, slot: &Slot) -> Result<(), Fault> {
                    $log_call!(log.simple(Call::exit("Run").with_data(slot.value)))
                }

                $($asynchronous)? fn complete_run(
                    log: &mut Log,
                    slot: &mut Slot,
                ) -> Result<Outcome<Self>, Fault> {
                    $log_call!(log.simple(Call::completion("Run").with_data(slot.value)))?;

                    if log.event.bits & GUARD_B == 0 {
                        return Ok(Unhandled);
                    }

                    slot.value += 2;

                    Ok(Transition(
                        Target::from(State::Wait).with(Effect::Completed),
                    ))
                }

                $($asynchronous)? fn enter_wait(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.simple(Call::entry("Wait")))
                }

                $($asynchronous)? fn leave_wait(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.simple(Call::exit("Wait")))
                }

                $($asynchronous)? fn complete_wait(log: &mut Log) -> Result<Outcome<Self>, Fault> {
                    $log_call!(log.simple(Call::completion("Wait")))?;

                    match log.event.kind == GO && log.event.bits & GUARD_C != 0 {
                        true => Ok(Transition(Target::from(State::Idle).with(Effect::Wake))),
                        false => Ok(Unhandled),
                    }
                }

                #[effect]
                $($asynchronous)? fn apply(effect: Effect, log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.simple(Call::effect(effect.name())))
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

flat!(blocking, [], blocking_log);

flat!(awaitable, [async], awaitable_log);
