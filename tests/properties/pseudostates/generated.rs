//! The `pseudostates` fixture as machines that `#[state_machine]` generates,
//! one for each engine.
//!
//! A macro writes the code once for both, so that the machines cannot drift
//! apart. No function of the blocking machine is `async`. Every function of the
//! awaitable machine except the functions of the final states is an `async fn`.
//! Each call of these functions writes its entry to the trace, then suspends as
//! often as the step asks, and then fails if the step selects the call.

use sotu::prelude::*;

use super::description::description;
use super::{
    AGAIN, BACK, BEGIN, DIG, END, ENTER, Effect, Exit, HOLD, LOCAL, MIX, PARK, RECALL, SEAL, SHED,
    SPLIT, SWAP, WARM,
};
use crate::harness::{
    Fault, GUARD_A, GUARD_B, GUARD_C, GUARD_D, Input, Log, Slot, awaitable_log, blocking_log,
};
use crate::model::{Call, Description, Name};
use crate::subject::Fixture;

/// Writes the module `$module` with the machine of one engine.
/// `$asynchronous` stands before each function that the engine calls, and
/// `$log_call` writes the calls of these functions to the trace.
macro_rules! pseudostates {
    ($module:ident, [$($asynchronous:ident)?], $log_call:ident) => {
        pub mod $module {
            use super::*;

            /// The machine. Its counter is the data that the effects change and that the
            /// choice functions read.
            pub struct Pseudostates {
                counter: u32,
            }

            #[state_machine(
                initial = Target::from(State::Idle).with(Effect::Begin),
                event = input: Input,
                context = log: Log,
                effect = Effect,
                error = Fault,
                exit_point = Exit,
            )]
            impl Pseudostates {
                #[state(entry = enter_idle, exit = leave_idle)]
                $($asynchronous)? fn idle(
                    input: &Input,
                    log: &mut Log,
                ) -> Result<Outcome<Self>, Fault> {
                    $log_call!(log.simple(Call::event("Idle")))?;

                    Ok(match input.kind {
                        BEGIN => Transition(Choice::Route.into()).with(Effect::Tick),
                        ENTER => Transition(
                            Target::from(State::Heating {
                                slot: Slot::new("Heating", input.bits),
                            })
                            .with(Effect::Taken),
                        ),
                        WARM => Transition(Target::from(CompositeState::Warm).with(Effect::Taken)),
                        HOLD => Defer,
                        END => Transition(Target::from(State::Over)),
                        DIG => Transition(Target::from(CompositeState::Pit).with(Effect::Taken)),
                        RECALL if input.bits & GUARD_A != 0 => {
                            Transition(Target::history(CompositeState::Warm).with(Effect::Taken))
                        }
                        RECALL if input.bits & GUARD_B != 0 => {
                            Transition(Target::history(CompositeState::Shed).with(Effect::Taken))
                        }
                        RECALL if input.bits & GUARD_C != 0 => {
                            Transition(Target::history(CompositeState::Bin).with(Effect::Taken))
                        }
                        RECALL => {
                            Transition(Target::history(CompositeState::Plant).with(Effect::Taken))
                        }
                        SHED if input.bits & GUARD_A != 0 => Transition(
                            Target::from(State::Parcel {
                                slot: Slot::new("Parcel", input.bits),
                            })
                            .with(Effect::Taken),
                        ),
                        SHED => Transition(Target::from(CompositeState::Shed).with(Effect::Taken)),
                        _ => Unhandled,
                    })
                }

                #[composite_state(
                    initial = Target::from(Choice::Seed).with(Effect::PlantInitial),
                    entry = enter_plant,
                    exit = leave_plant,
                    completion = complete_plant,
                    history = shallow,
                )]
                $($asynchronous)? fn plant(
                    input: &Input,
                    log: &mut Log,
                ) -> Result<Outcome<Self>, Fault> {
                    $log_call!(log.composite(Call::event("Plant")))?;

                    Ok(match input.kind {
                        HOLD => Defer,
                        PARK => Transition(Target::from(State::Idle).with(Effect::Taken)),
                        LOCAL => LocalTransition(Target::from(Choice::Split).with(Effect::Tick)),
                        AGAIN => Transition(Target::from(Choice::Seed).with(Effect::Tick)),
                        BACK => LocalTransition(
                            Target::history(CompositeState::Plant).with(Effect::Taken),
                        ),
                        _ => Unhandled,
                    })
                }

                #[composite_state(
                    parent = plant,
                    initial = Target::from(State::Heating {
                        slot: Slot::new("Heating", 1),
                    })
                    .with(Effect::WarmInitial),
                    entry = enter_warm,
                    exit = leave_warm,
                    history = deep(
                        Target::from(State::Heating {
                            slot: Slot::new("Heating", 2),
                        })
                        .with(Effect::Taken)
                    ),
                )]
                $($asynchronous)? fn warm(
                    input: &Input,
                    log: &mut Log,
                ) -> Result<Outcome<Self>, Fault> {
                    $log_call!(log.composite(Call::event("Warm")))?;

                    Ok(match input.kind {
                        PARK => Defer,
                        LOCAL => LocalTransition(Target::from(Choice::Mix).with(Effect::Taken)),
                        _ => Unhandled,
                    })
                }

                #[state(parent = warm, entry = enter_heating, exit = leave_heating)]
                $($asynchronous)? fn heating(
                    input: &Input,
                    log: &mut Log,
                    slot: &mut Slot,
                ) -> Result<Outcome<Self>, Fault> {
                    $log_call!(log.simple(Call::event("Heating").with_data(slot.value)))?;

                    Ok(match input.kind {
                        SWAP => Transition(Target::from(State::Cooling).with(Effect::Taken)),
                        SPLIT => Transition(Choice::Split.into()).with(Effect::Tick),
                        PARK => Defer,
                        BACK => {
                            Transition(Target::history(CompositeState::Warm).with(Effect::Taken))
                        }
                        END => Transition(Target::terminate().with(Effect::Taken)),
                        _ => Unhandled,
                    })
                }

                #[state(parent = warm, entry = enter_cooling, exit = leave_cooling)]
                $($asynchronous)? fn cooling(
                    input: &Input,
                    log: &mut Log,
                ) -> Result<Outcome<Self>, Fault> {
                    $log_call!(log.simple(Call::event("Cooling")))?;

                    Ok(match input.kind {
                        SWAP => Transition(
                            Target::from(State::Heating {
                                slot: Slot::new("Heating", input.bits),
                            })
                            .with(Effect::Taken),
                        ),
                        MIX => Transition(Choice::Mix.into()).with(Effect::Tick),
                        BACK => {
                            Transition(Target::history(CompositeState::Warm).with(Effect::Taken))
                        }
                        HOLD => Handled,
                        END => Transition(Target::exit(Exit::Out).with(Effect::Taken)),
                        _ => Unhandled,
                    })
                }

                #[state(
                    parent = plant,
                    entry = enter_rest,
                    exit = leave_rest,
                    completion = complete_rest,
                )]
                $($asynchronous)? fn rest(
                    input: &Input,
                    log: &mut Log,
                ) -> Result<Outcome<Self>, Fault> {
                    $log_call!(log.simple(Call::event("Rest")))?;

                    Ok(match input.kind {
                        SPLIT => Transition(Choice::Split.into()).with(Effect::Tick),
                        SEAL => Transition(Target::from(State::Spent)),
                        DIG => Transition(Target::from(CompositeState::Pit).with(Effect::Taken)),
                        _ => Unhandled,
                    })
                }

                #[final_state(parent = plant)]
                fn spent() {}

                #[composite_state(
                    parent = plant,
                    initial = Target::from(Choice::Fork),
                    entry = enter_pit,
                    exit = leave_pit,
                )]
                $($asynchronous)? fn pit(
                    input: &Input,
                    log: &mut Log,
                ) -> Result<Outcome<Self>, Fault> {
                    $log_call!(log.composite(Call::event("Pit")))?;

                    Ok(match input.kind {
                        DIG => Transition(Target::from(State::Rest).with(Effect::Taken)),
                        _ => Unhandled,
                    })
                }

                #[state(parent = pit, entry = enter_hole, exit = leave_hole)]
                $($asynchronous)? fn hole(
                    input: &Input,
                    log: &mut Log,
                ) -> Result<Outcome<Self>, Fault> {
                    $log_call!(log.simple(Call::event("Hole")))?;

                    Ok(match input.kind {
                        SPLIT => Transition(Choice::Split.into()).with(Effect::Tick),
                        _ => Unhandled,
                    })
                }

                #[composite_state(
                    initial = Target::from(CompositeState::Bin).with(Effect::ShedInitial),
                    entry = enter_shed,
                    exit = leave_shed,
                    history = deep,
                )]
                $($asynchronous)? fn shed(
                    input: &Input,
                    log: &mut Log,
                ) -> Result<Outcome<Self>, Fault> {
                    $log_call!(log.composite(Call::event("Shed")))?;

                    Ok(match input.kind {
                        PARK => Transition(Target::from(State::Idle).with(Effect::Taken)),
                        AGAIN => {
                            Transition(Target::history(CompositeState::Shed).with(Effect::Taken))
                        }
                        _ => Unhandled,
                    })
                }

                #[composite_state(
                    parent = shed,
                    initial = Target::from(State::Sack).with(Effect::BinInitial),
                    entry = enter_bin,
                    exit = leave_bin,
                    history = shallow(State::Sack),
                )]
                $($asynchronous)? fn bin(
                    input: &Input,
                    log: &mut Log,
                ) -> Result<Outcome<Self>, Fault> {
                    $log_call!(log.composite(Call::event("Bin")))?;

                    Ok(match input.kind {
                        LOCAL => LocalTransition(
                            Target::history(CompositeState::Bin).with(Effect::Taken),
                        ),
                        _ => Unhandled,
                    })
                }

                #[state(parent = bin, entry = enter_parcel, exit = leave_parcel)]
                $($asynchronous)? fn parcel(
                    input: &Input,
                    log: &mut Log,
                    slot: &mut Slot,
                ) -> Result<Outcome<Self>, Fault> {
                    $log_call!(log.simple(Call::event("Parcel").with_data(slot.value)))?;

                    Ok(match input.kind {
                        SWAP => Transition(Target::from(State::Sack).with(Effect::Taken)),
                        HOLD => {
                            slot.value += 1;

                            Handled
                        }
                        SEAL => Transition(Target::from(State::Lid)),
                        BACK => {
                            Transition(Target::history(CompositeState::Bin).with(Effect::Taken))
                        }
                        _ => Unhandled,
                    })
                }

                #[state(parent = bin, entry = enter_sack, exit = leave_sack)]
                $($asynchronous)? fn sack(
                    input: &Input,
                    log: &mut Log,
                ) -> Result<Outcome<Self>, Fault> {
                    $log_call!(log.simple(Call::event("Sack")))?;

                    Ok(match input.kind {
                        SWAP => Transition(
                            Target::from(State::Parcel {
                                slot: Slot::new("Parcel", input.bits),
                            })
                            .with(Effect::Taken),
                        ),
                        SEAL => Transition(Target::from(State::Lid)),
                        BACK => {
                            Transition(Target::history(CompositeState::Shed).with(Effect::Taken))
                        }
                        _ => Unhandled,
                    })
                }

                #[final_state(parent = bin)]
                fn lid() {}

                #[final_state]
                fn over() {}

                #[choice]
                $($asynchronous)? fn route(&self, log: &mut Log) -> Result<Target<Self>, Fault> {
                    $log_call!(log.simple(Call::choice("Route")))?;

                    let bits = log.event.bits;

                    Ok(if self.counter >= 2 {
                        Target::from(State::Heating {
                            slot: Slot::new("Heating", bits),
                        })
                        .with(Effect::Taken)
                    } else if bits & GUARD_A != 0 {
                        Target::from(CompositeState::Warm).with(Effect::Taken)
                    } else if bits & GUARD_B != 0 {
                        Target::from(Choice::Seed).with(Effect::Taken)
                    } else {
                        Target::from(CompositeState::Plant).with(Effect::Tick)
                    })
                }

                #[choice(parent = plant)]
                $($asynchronous)? fn seed(&self, log: &mut Log) -> Result<Target<Self>, Fault> {
                    $log_call!(log.simple(Call::choice("Seed")))?;

                    let bits = log.event.bits;

                    Ok(if bits & GUARD_B != 0 {
                        Target::from(Choice::Mix).with(Effect::Taken)
                    } else if self.counter >= 1 {
                        Target::from(State::Rest).with(Effect::Tick)
                    } else {
                        Target::from(CompositeState::Warm).with(Effect::Taken)
                    })
                }

                #[choice(parent = pit)]
                $($asynchronous)? fn fork(&self, log: &mut Log) -> Result<Target<Self>, Fault> {
                    $log_call!(log.simple(Call::choice("Fork")))?;

                    let bits = log.event.bits;

                    Ok(if bits & (GUARD_A | GUARD_D) != 0 {
                        Target::from(State::Idle).with(Effect::Taken)
                    } else if bits & GUARD_B != 0 {
                        Target::from(State::Rest).with(Effect::Tick)
                    } else {
                        Target::from(State::Hole).with(Effect::Taken)
                    })
                }

                #[choice(parent = warm)]
                $($asynchronous)? fn mix(&self, log: &mut Log) -> Result<Target<Self>, Fault> {
                    $log_call!(log.simple(Call::choice("Mix")))?;

                    let bits = log.event.bits;

                    Ok(if bits & GUARD_D != 0 {
                        Target::from(Choice::Split).with(Effect::Taken)
                    } else if bits & GUARD_C == 0 && self.counter >= 3 {
                        Target::from(State::Rest).with(Effect::Tick)
                    } else if bits & GUARD_A != 0 {
                        Target::from(State::Heating {
                            slot: Slot::new("Heating", bits),
                        })
                        .with(Effect::Taken)
                    } else {
                        Target::from(State::Cooling).with(Effect::Taken)
                    })
                }

                #[choice(parent = plant)]
                $($asynchronous)? fn split(&self, log: &mut Log) -> Result<Target<Self>, Fault> {
                    $log_call!(log.simple(Call::choice("Split")))?;

                    let bits = log.event.bits;

                    Ok(if bits & GUARD_D != 0 {
                        Target::from(State::Idle).with(Effect::Taken)
                    } else if self.counter >= 4 {
                        Target::exit(Exit::Out).with(Effect::Taken)
                    } else if bits & GUARD_A != 0 {
                        Target::terminate().with(Effect::Taken)
                    } else {
                        Target::from(State::Cooling).with(Effect::Tick)
                    })
                }

                $($asynchronous)? fn enter_idle(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.simple(Call::entry("Idle")))
                }

                $($asynchronous)? fn leave_idle(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.simple(Call::exit("Idle")))
                }

                $($asynchronous)? fn enter_plant(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.composite(Call::entry("Plant")))
                }

                $($asynchronous)? fn leave_plant(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.composite(Call::exit("Plant")))
                }

                $($asynchronous)? fn complete_plant(log: &mut Log) -> Result<Outcome<Self>, Fault> {
                    $log_call!(log.composite(Call::completion("Plant")))?;

                    match log.event.bits & GUARD_B != 0 {
                        true => Ok(Transition(
                            Target::from(State::Idle).with(Effect::Completed),
                        )),
                        false => Ok(Unhandled),
                    }
                }

                $($asynchronous)? fn enter_warm(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.composite(Call::entry("Warm")))
                }

                $($asynchronous)? fn leave_warm(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.composite(Call::exit("Warm")))
                }

                $($asynchronous)? fn enter_heating(
                    log: &mut Log,
                    slot: &mut Slot,
                ) -> Result<(), Fault> {
                    slot.enter();

                    $log_call!(log.simple(Call::entry("Heating").with_data(slot.value)))
                }

                $($asynchronous)? fn leave_heating(
                    log: &mut Log,
                    slot: &Slot,
                ) -> Result<(), Fault> {
                    $log_call!(log.simple(Call::exit("Heating").with_data(slot.value)))
                }

                $($asynchronous)? fn enter_cooling(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.simple(Call::entry("Cooling")))
                }

                $($asynchronous)? fn leave_cooling(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.simple(Call::exit("Cooling")))
                }

                $($asynchronous)? fn enter_rest(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.simple(Call::entry("Rest")))
                }

                $($asynchronous)? fn leave_rest(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.simple(Call::exit("Rest")))
                }

                $($asynchronous)? fn enter_pit(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.composite(Call::entry("Pit")))
                }

                $($asynchronous)? fn leave_pit(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.composite(Call::exit("Pit")))
                }

                $($asynchronous)? fn enter_hole(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.simple(Call::entry("Hole")))
                }

                $($asynchronous)? fn leave_hole(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.simple(Call::exit("Hole")))
                }

                $($asynchronous)? fn enter_shed(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.composite(Call::entry("Shed")))
                }

                $($asynchronous)? fn leave_shed(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.composite(Call::exit("Shed")))
                }

                $($asynchronous)? fn enter_bin(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.composite(Call::entry("Bin")))
                }

                $($asynchronous)? fn leave_bin(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.composite(Call::exit("Bin")))
                }

                $($asynchronous)? fn enter_parcel(
                    log: &mut Log,
                    slot: &mut Slot,
                ) -> Result<(), Fault> {
                    slot.enter();

                    $log_call!(log.simple(Call::entry("Parcel").with_data(slot.value)))
                }

                $($asynchronous)? fn leave_parcel(log: &mut Log, slot: &Slot) -> Result<(), Fault> {
                    $log_call!(log.simple(Call::exit("Parcel").with_data(slot.value)))
                }

                $($asynchronous)? fn enter_sack(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.simple(Call::entry("Sack")))
                }

                $($asynchronous)? fn leave_sack(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.simple(Call::exit("Sack")))
                }

                $($asynchronous)? fn complete_rest(log: &mut Log) -> Result<Outcome<Self>, Fault> {
                    $log_call!(log.simple(Call::completion("Rest")))?;

                    match log.event.bits & GUARD_D != 0 {
                        true => Ok(Transition(Choice::Split.into()).with(Effect::Tick)),
                        false => Ok(Unhandled),
                    }
                }

                #[effect]
                $($asynchronous)? fn apply(
                    &mut self,
                    effect: Effect,
                    log: &mut Log,
                ) -> Result<(), Fault> {
                    $log_call!(log.simple(Call::effect(effect.name())))?;

                    match effect {
                        Effect::Begin => self.counter = 0,
                        Effect::Tick => self.counter += 1,
                        Effect::Taken
                        | Effect::PlantInitial
                        | Effect::WarmInitial
                        | Effect::ShedInitial
                        | Effect::BinInitial
                        | Effect::Completed => {}
                    }

                    Ok(())
                }
            }

            impl Fixture for Pseudostates {
                const KINDS: u32 = 16;
                const CHOICES: bool = true;

                fn new() -> Self {
                    Self { counter: 0 }
                }

                fn description() -> Description {
                    description()
                }

                fn leaf(state: &State) -> (Name, Option<u32>) {
                    match state {
                        State::Idle => ("Idle", None),
                        State::Heating { slot } => ("Heating", Some(slot.value)),
                        State::Cooling => ("Cooling", None),
                        State::Rest => ("Rest", None),
                        State::Spent => ("Spent", None),
                        State::Hole => ("Hole", None),
                        State::Over => ("Over", None),
                        State::Parcel { slot } => ("Parcel", Some(slot.value)),
                        State::Sack => ("Sack", None),
                        State::Lid => ("Lid", None),
                    }
                }

                fn state(leaf: Name, data: Option<u32>) -> State {
                    match (leaf, data) {
                        ("Idle", None) => State::Idle,
                        ("Heating", Some(value)) => State::Heating {
                            slot: Slot::entered("Heating", value),
                        },
                        ("Cooling", None) => State::Cooling,
                        ("Rest", None) => State::Rest,
                        ("Spent", None) => State::Spent,
                        ("Hole", None) => State::Hole,
                        ("Over", None) => State::Over,
                        ("Parcel", Some(value)) => State::Parcel {
                            slot: Slot::entered("Parcel", value),
                        },
                        ("Sack", None) => State::Sack,
                        ("Lid", None) => State::Lid,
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

pseudostates!(blocking, [], blocking_log);

pseudostates!(awaitable, [async], awaitable_log);
