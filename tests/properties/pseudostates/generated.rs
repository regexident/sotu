//! The `pseudostates` fixture as a machine that `#[state_machine]` generates.

use sotu::prelude::*;

use super::description::description;
use super::{
    AGAIN, BACK, BEGIN, END, ENTER, Effect, Exit, HOLD, LOCAL, MIX, PARK, RECALL, SEAL, SPLIT,
    SWAP, WARM,
};
use crate::harness::{Fault, GUARD_A, GUARD_B, GUARD_C, GUARD_D, Input, Log, Slot};
use crate::model::{Call, Description, Name};
use crate::subject::Fixture;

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
    fn idle(input: &Input, log: &mut Log) -> Result<Outcome<Self>, Fault> {
        log.simple(Call::event("Idle"))?;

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
            RECALL if input.bits & GUARD_A != 0 => {
                Transition(Target::history(CompositeState::Warm).with(Effect::Taken))
            }
            RECALL => Transition(Target::history(CompositeState::Plant).with(Effect::Taken)),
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
    fn plant(input: &Input, log: &mut Log) -> Result<Outcome<Self>, Fault> {
        log.composite(Call::event("Plant"))?;

        Ok(match input.kind {
            HOLD => Defer,
            PARK => Transition(Target::from(State::Idle).with(Effect::Taken)),
            LOCAL => LocalTransition(Target::from(Choice::Split).with(Effect::Tick)),
            AGAIN => Transition(Target::from(Choice::Seed).with(Effect::Tick)),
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
    fn warm(input: &Input, log: &mut Log) -> Result<Outcome<Self>, Fault> {
        log.composite(Call::event("Warm"))?;

        Ok(match input.kind {
            PARK => Defer,
            LOCAL => LocalTransition(Target::from(Choice::Mix).with(Effect::Taken)),
            _ => Unhandled,
        })
    }

    #[state(parent = warm, entry = enter_heating, exit = leave_heating)]
    fn heating(input: &Input, log: &mut Log, slot: &mut Slot) -> Result<Outcome<Self>, Fault> {
        log.simple(Call::event("Heating").with_data(slot.value))?;

        Ok(match input.kind {
            SWAP => Transition(Target::from(State::Cooling).with(Effect::Taken)),
            SPLIT => Transition(Choice::Split.into()).with(Effect::Tick),
            PARK => Defer,
            BACK => Transition(Target::history(CompositeState::Warm).with(Effect::Taken)),
            END => Transition(Target::terminate().with(Effect::Taken)),
            _ => Unhandled,
        })
    }

    #[state(parent = warm, entry = enter_cooling, exit = leave_cooling)]
    fn cooling(input: &Input, log: &mut Log) -> Result<Outcome<Self>, Fault> {
        log.simple(Call::event("Cooling"))?;

        Ok(match input.kind {
            SWAP => Transition(
                Target::from(State::Heating {
                    slot: Slot::new("Heating", input.bits),
                })
                .with(Effect::Taken),
            ),
            MIX => Transition(Choice::Mix.into()).with(Effect::Tick),
            BACK => Transition(Target::history(CompositeState::Warm).with(Effect::Taken)),
            HOLD => Handled,
            END => Transition(Target::exit(Exit::Out).with(Effect::Taken)),
            _ => Unhandled,
        })
    }

    #[state(parent = plant, entry = enter_rest, exit = leave_rest, completion = complete_rest)]
    fn rest(input: &Input, log: &mut Log) -> Result<Outcome<Self>, Fault> {
        log.simple(Call::event("Rest"))?;

        Ok(match input.kind {
            SPLIT => Transition(Choice::Split.into()).with(Effect::Tick),
            SEAL => Transition(Target::from(State::Spent)),
            _ => Unhandled,
        })
    }

    #[final_state(parent = plant)]
    fn spent() {}

    #[final_state]
    fn over() {}

    #[choice]
    fn route(&self, log: &mut Log) -> Result<Target<Self>, Fault> {
        log.simple(Call::choice("Route"))?;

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
    fn seed(&self, log: &mut Log) -> Result<Target<Self>, Fault> {
        log.simple(Call::choice("Seed"))?;

        let bits = log.event.bits;

        Ok(if bits & GUARD_B != 0 {
            Target::from(Choice::Mix).with(Effect::Taken)
        } else if self.counter >= 1 {
            Target::from(State::Rest).with(Effect::Tick)
        } else {
            Target::from(CompositeState::Warm).with(Effect::Taken)
        })
    }

    #[choice(parent = warm)]
    fn mix(&self, log: &mut Log) -> Result<Target<Self>, Fault> {
        log.simple(Call::choice("Mix"))?;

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
    fn split(&self, log: &mut Log) -> Result<Target<Self>, Fault> {
        log.simple(Call::choice("Split"))?;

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

    fn enter_idle(log: &mut Log) -> Result<(), Fault> {
        log.simple(Call::entry("Idle"))
    }

    fn leave_idle(log: &mut Log) -> Result<(), Fault> {
        log.simple(Call::exit("Idle"))
    }

    fn enter_plant(log: &mut Log) -> Result<(), Fault> {
        log.composite(Call::entry("Plant"))
    }

    fn leave_plant(log: &mut Log) -> Result<(), Fault> {
        log.composite(Call::exit("Plant"))
    }

    fn complete_plant(log: &mut Log) -> Result<Outcome<Self>, Fault> {
        log.composite(Call::completion("Plant"))?;

        match log.event.bits & GUARD_B != 0 {
            true => Ok(Transition(
                Target::from(State::Idle).with(Effect::Completed),
            )),
            false => Ok(Unhandled),
        }
    }

    fn enter_warm(log: &mut Log) -> Result<(), Fault> {
        log.composite(Call::entry("Warm"))
    }

    fn leave_warm(log: &mut Log) -> Result<(), Fault> {
        log.composite(Call::exit("Warm"))
    }

    fn enter_heating(log: &mut Log, slot: &mut Slot) -> Result<(), Fault> {
        slot.enter();

        log.simple(Call::entry("Heating").with_data(slot.value))
    }

    fn leave_heating(log: &mut Log, slot: &Slot) -> Result<(), Fault> {
        log.simple(Call::exit("Heating").with_data(slot.value))
    }

    fn enter_cooling(log: &mut Log) -> Result<(), Fault> {
        log.simple(Call::entry("Cooling"))
    }

    fn leave_cooling(log: &mut Log) -> Result<(), Fault> {
        log.simple(Call::exit("Cooling"))
    }

    fn enter_rest(log: &mut Log) -> Result<(), Fault> {
        log.simple(Call::entry("Rest"))
    }

    fn leave_rest(log: &mut Log) -> Result<(), Fault> {
        log.simple(Call::exit("Rest"))
    }

    fn complete_rest(log: &mut Log) -> Result<Outcome<Self>, Fault> {
        log.simple(Call::completion("Rest"))?;

        match log.event.bits & GUARD_D != 0 {
            true => Ok(Transition(Choice::Split.into()).with(Effect::Tick)),
            false => Ok(Unhandled),
        }
    }

    #[effect]
    fn apply(&mut self, effect: Effect, log: &mut Log) -> Result<(), Fault> {
        log.simple(Call::effect(effect.name()))?;

        match effect {
            Effect::Begin => self.counter = 0,
            Effect::Tick => self.counter += 1,
            Effect::Taken | Effect::PlantInitial | Effect::WarmInitial | Effect::Completed => {}
        }

        Ok(())
    }
}

impl Fixture for Pseudostates {
    const KINDS: u32 = 14;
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
            State::Over => ("Over", None),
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
            ("Over", None) => State::Over,
            _ => panic!("the fixture has no state `{leaf}` with the data {data:?}"),
        }
    }

    fn exit_point(exit_point: &Exit) -> Name {
        exit_point.name()
    }
}
