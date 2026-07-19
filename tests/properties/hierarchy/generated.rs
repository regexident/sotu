//! The `hierarchy` fixture as machines that `#[state_machine]` generates.
//!
//! The two machines differ in the key `recovery` and its function only. A macro
//! writes the code once for both, so that the machines cannot drift apart.

use sotu::prelude::*;

use super::description::description;
use super::{AGAIN, CLOSE, END, ENTER, Effect, Exit, HOLD, LEAVE, LOCAL, PING, SEAL, SWAP, UP};
use crate::harness::{Fault, GUARD_A, GUARD_B, GUARD_C, GUARD_D, Input, Log, Slot};
use crate::model::{Call, Description, Name};
use crate::subject::Fixture;

/// Writes the module `$module` with a machine. The machine has the keys
/// `$key` in its attribute and the functions `$recovery` in its block, and its
/// description has a recovery function if `$recovers` is `true`.
macro_rules! hierarchy {
    ($module:ident, $recovers:literal, [$($key:tt)*], [$($recovery:item)*]) => {
        pub mod $module {
            use super::*;

            /// The machine. It holds no data of its own.
            pub struct Hierarchy;

            #[state_machine(
                initial = Target::from(CompositeState::Run).with(Effect::Start),
                event = input: Input,
                context = log: Log,
                effect = Effect,
                error = Fault,
                exit_point = Exit,
                $($key)*
            )]
            impl Hierarchy {
                #[state(entry = enter_idle, exit = leave_idle)]
                fn idle(input: &Input, log: &mut Log) -> Result<Outcome<Self>, Fault> {
                    log.simple(Call::event("Idle"))?;

                    Ok(match input.kind {
                        ENTER => Transition(
                            Target::from(State::Step {
                                slot: Slot::new("Step", input.bits),
                            })
                            .with(Effect::Taken),
                        ),
                        PING => Handled,
                        HOLD => Defer,
                        END => Transition(Target::from(State::Done)),
                        _ => Unhandled,
                    })
                }

                #[composite_state(
                    initial = Target::from(CompositeState::Work).with(Effect::RunInitial),
                    entry = enter_run,
                    exit = leave_run,
                    completion = complete_run,
                )]
                fn run(input: &Input, log: &mut Log) -> Result<Outcome<Self>, Fault> {
                    log.composite(Call::event("Run"))?;

                    Ok(match input.kind {
                        LEAVE => Transition(Target::from(State::Idle).with(Effect::Left)),
                        PING if input.bits & GUARD_A == 0 => Handled,
                        LOCAL => LocalTransition(Target::from(State::Rest).with(Effect::Taken)),
                        AGAIN => Transition(Target::from(CompositeState::Run).with(Effect::Taken)),
                        END => Transition(Target::exit(Exit::Finished).with(Effect::Taken)),
                        CLOSE => Transition(Target::from(State::Closed)),
                        _ => Unhandled,
                    })
                }

                #[composite_state(
                    parent = run,
                    initial = Target::from(State::Step {
                        slot: Slot::new("Step", 1),
                    })
                    .with(Effect::WorkInitial),
                    entry = enter_work,
                    exit = leave_work,
                    completion = complete_work,
                )]
                fn work(input: &Input, log: &mut Log) -> Result<Outcome<Self>, Fault> {
                    log.composite(Call::event("Work"))?;

                    Ok(match input.kind {
                        LOCAL => LocalTransition(Target::from(State::Pause).with(Effect::Taken)),
                        SEAL => Transition(Target::from(State::Sealed)),
                        AGAIN if input.bits & GUARD_B != 0 => {
                            Transition(Target::from(CompositeState::Work).with(Effect::Taken))
                        }
                        _ => Unhandled,
                    })
                }

                #[state(parent = work, entry = enter_step, exit = leave_step)]
                fn step(
                    input: &Input,
                    log: &mut Log,
                    slot: &mut Slot,
                ) -> Result<Outcome<Self>, Fault> {
                    log.simple(Call::event("Step").with_data(slot.value))?;

                    Ok(match input.kind {
                        SWAP => Transition(Target::from(State::Pause).with(Effect::Taken)),
                        UP => Transition(Target::from(CompositeState::Work).with(Effect::Taken)),
                        PING if input.bits & GUARD_A != 0 => {
                            slot.value += 2;

                            Handled
                        }
                        END => Transition(Target::terminate().with(Effect::Taken)),
                        _ => Unhandled,
                    })
                }

                #[state(parent = work, entry = enter_pause, exit = leave_pause)]
                fn pause(input: &Input, log: &mut Log) -> Result<Outcome<Self>, Fault> {
                    log.simple(Call::event("Pause"))?;

                    Ok(match input.kind {
                        SWAP if input.bits & GUARD_B != 0 => Transition(
                            Target::from(State::Step {
                                slot: Slot::new("Step", input.bits),
                            })
                            .with(Effect::Taken),
                        ),
                        SWAP => Transition(Target::from(State::Rest).with(Effect::Taken)),
                        UP => Transition(Target::from(CompositeState::Run).with(Effect::Taken)),
                        END => Transition(Target::exit(Exit::Aborted).with(Effect::Taken)),
                        HOLD => Defer,
                        _ => Unhandled,
                    })
                }

                #[final_state(parent = work)]
                fn sealed() {}

                #[state(parent = run, entry = enter_rest, exit = leave_rest, completion = complete_rest)]
                fn rest(input: &Input, log: &mut Log) -> Result<Outcome<Self>, Fault> {
                    log.simple(Call::event("Rest"))?;

                    Ok(match input.kind {
                        SWAP => Transition(Target::from(CompositeState::Work).with(Effect::Taken)),
                        _ => Unhandled,
                    })
                }

                #[final_state(parent = run)]
                fn closed() {}

                #[final_state]
                fn done() {}

                fn enter_idle(log: &mut Log) -> Result<(), Fault> {
                    log.simple(Call::entry("Idle"))
                }

                fn leave_idle(log: &mut Log) -> Result<(), Fault> {
                    log.simple(Call::exit("Idle"))
                }

                fn enter_run(log: &mut Log) -> Result<(), Fault> {
                    log.composite(Call::entry("Run"))
                }

                fn leave_run(log: &mut Log) -> Result<(), Fault> {
                    log.composite(Call::exit("Run"))
                }

                fn complete_run(log: &mut Log) -> Result<Outcome<Self>, Fault> {
                    log.composite(Call::completion("Run"))?;

                    match log.event.bits & GUARD_D != 0 {
                        true => Ok(Transition(Target::from(State::Idle).with(Effect::Completed))),
                        false => Ok(Unhandled),
                    }
                }

                fn enter_work(log: &mut Log) -> Result<(), Fault> {
                    log.composite(Call::entry("Work"))
                }

                fn leave_work(log: &mut Log) -> Result<(), Fault> {
                    log.composite(Call::exit("Work"))
                }

                fn complete_work(log: &mut Log) -> Result<Outcome<Self>, Fault> {
                    log.composite(Call::completion("Work"))?;

                    match log.event.bits & GUARD_C != 0 {
                        true => Ok(Transition(Target::from(State::Rest).with(Effect::Completed))),
                        false => Ok(Unhandled),
                    }
                }

                fn enter_step(log: &mut Log, slot: &mut Slot) -> Result<(), Fault> {
                    slot.enter();

                    log.simple(Call::entry("Step").with_data(slot.value))
                }

                fn leave_step(log: &mut Log, slot: &Slot) -> Result<(), Fault> {
                    log.simple(Call::exit("Step").with_data(slot.value))
                }

                fn enter_pause(log: &mut Log) -> Result<(), Fault> {
                    log.simple(Call::entry("Pause"))
                }

                fn leave_pause(log: &mut Log) -> Result<(), Fault> {
                    log.simple(Call::exit("Pause"))
                }

                fn enter_rest(log: &mut Log) -> Result<(), Fault> {
                    log.simple(Call::entry("Rest"))
                }

                fn leave_rest(log: &mut Log) -> Result<(), Fault> {
                    log.simple(Call::exit("Rest"))
                }

                fn complete_rest(log: &mut Log) -> Result<Outcome<Self>, Fault> {
                    log.simple(Call::completion("Rest"))?;

                    match log.event.bits & (GUARD_A | GUARD_C) == GUARD_A | GUARD_C {
                        true => Ok(Transition(
                            Target::from(State::Pause).with(Effect::Completed),
                        )),
                        false => Ok(Unhandled),
                    }
                }

                #[effect]
                fn apply(effect: Effect, log: &mut Log) -> Result<(), Fault> {
                    log.simple(Call::effect(effect.name()))
                }

                $($recovery)*
            }

            impl Fixture for Hierarchy {
                const KINDS: u32 = 11;

                fn new() -> Self {
                    Self
                }

                fn description() -> Description {
                    description($recovers)
                }

                fn leaf(state: &State) -> (Name, Option<u32>) {
                    match state {
                        State::Idle => ("Idle", None),
                        State::Step { slot } => ("Step", Some(slot.value)),
                        State::Pause => ("Pause", None),
                        State::Rest => ("Rest", None),
                        State::Sealed => ("Sealed", None),
                        State::Closed => ("Closed", None),
                        State::Done => ("Done", None),
                    }
                }

                fn state(leaf: Name, data: Option<u32>) -> State {
                    match (leaf, data) {
                        ("Idle", None) => State::Idle,
                        ("Step", Some(value)) => State::Step {
                            slot: Slot::entered("Step", value),
                        },
                        ("Pause", None) => State::Pause,
                        ("Rest", None) => State::Rest,
                        ("Sealed", None) => State::Sealed,
                        ("Closed", None) => State::Closed,
                        ("Done", None) => State::Done,
                        _ => panic!("the fixture has no state `{leaf}` with the data {data:?}"),
                    }
                }

                fn exit_point(exit_point: &Exit) -> Name {
                    exit_point.name()
                }
            }
        }
    };
}

hierarchy!(plain, false, [], []);

hierarchy!(
    recovering,
    true,
    [recovery = recover,],
    [
        fn recover(_error: &Fault, log: &mut Log) -> Target<Self> {
            log.note(Call::recovery());

            Target::from(State::Step {
                slot: Slot::new("Step", 9),
            })
            .with(Effect::Recovered)
        }
    ]
);
