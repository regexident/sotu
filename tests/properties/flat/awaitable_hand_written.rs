//! The `flat` fixture as a machine that implements the awaitable traits of the
//! library by hand, with public items only.
//!
//! Each call writes its entry to the trace, then suspends as often as the step
//! asks, and then fails if the step selects the call.

use sotu::awaitable::Behavior;
use sotu::prelude::*;
use sotu::{StateKind, StateNode};

use super::description::description;
use super::{Effect, Exit, GO, HALT, HOLD, LEAVE, PING, STOP};
use crate::harness::{Fault, GUARD_A, GUARD_B, GUARD_C, Input, Log, Slot};
use crate::model::{Call, Description, Name};
use crate::subject::Fixture;

/// The machine. It holds no data of its own.
pub struct Cycle;

/// The states of the machine.
pub enum State {
    Idle,
    Run(Slot),
    Wait,
    Over,
}

impl Machine for Cycle {
    type State = State;
    type CompositeState = Never;
    type Choice = Never;
    type SubmachineEntry = Never;
    type History = ();
    type Event = Input;
    type Context<'ctx, 'data: 'ctx> = Log;
    type Effect = Effect;
    type Error = Fault;
    type EntryPoint = Never;
    type ExitPoint = Exit;

    fn initial() -> Target<Self> {
        Target::state(State::Idle).with(Effect::Boot)
    }

    fn entry_point(entry_point: Never) -> Target<Self> {
        match entry_point {}
    }

    fn choice_parent(choice: &Never) -> Option<Never> {
        match *choice {}
    }
}

impl StateNode<Cycle> for State {
    fn parent(&self) -> Option<Never> {
        None
    }

    fn kind(&self) -> StateKind {
        match self {
            Self::Over => StateKind::Final,
            Self::Idle | Self::Run(_) | Self::Wait => StateKind::Simple,
        }
    }
}

impl Behavior for Cycle {
    async fn state_event<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut State,
        event: &Input,
        log: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, Fault> {
        match state {
            State::Idle => {
                log.simple_paused(Call::event("Idle")).await?;

                Ok(match event.kind {
                    GO => Transition(
                        Target::state(State::Run(Slot::new("Run", event.bits))).with(Effect::Start),
                    ),
                    PING => Handled,
                    HOLD => Defer,
                    STOP => Transition(Target::state(State::Over)),
                    HALT => Transition(Target::terminate().with(Effect::Halt)),
                    LEAVE => Transition(Target::exit(Exit::Left).with(Effect::Leave)),
                    _ => Unhandled,
                })
            }
            State::Run(slot) => {
                log.simple_paused(Call::event("Run").with_data(slot.value))
                    .await?;

                Ok(match event.kind {
                    GO if event.bits & GUARD_A != 0 => {
                        slot.value += 1;

                        Handled
                    }
                    GO => Transition(
                        Target::state(State::Run(Slot::new("Run", event.bits)))
                            .with(Effect::Restart),
                    ),
                    PING => Transition(Target::state(State::Idle).with(Effect::Stop)),
                    STOP => Transition(Target::state(State::Wait)),
                    HALT => Transition(Target::exit(Exit::Left)),
                    _ => Unhandled,
                })
            }
            State::Wait => {
                log.simple_paused(Call::event("Wait")).await?;

                Ok(match event.kind {
                    GO => Transition(Target::state(State::Idle).with(Effect::Wake)),
                    PING => Handled,
                    _ => Unhandled,
                })
            }
            // The engine offers each event to a final state, and the final
            // state leaves it unanswered without a call.
            State::Over => Ok(Unhandled),
        }
    }

    async fn composite_event<'ctx, 'data: 'ctx>(
        &mut self,
        composite: Never,
        _event: &Input,
        _log: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, Fault> {
        match composite {}
    }

    async fn state_entry<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut State,
        log: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Fault> {
        match state {
            State::Idle => log.simple_paused(Call::entry("Idle")).await,
            State::Run(slot) => {
                slot.enter();

                log.simple_paused(Call::entry("Run").with_data(slot.value))
                    .await
            }
            State::Wait => log.simple_paused(Call::entry("Wait")).await,
            State::Over => Ok(()),
        }
    }

    async fn state_exit<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut State,
        log: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Fault> {
        match state {
            State::Idle => log.simple_paused(Call::exit("Idle")).await,
            State::Run(slot) => {
                log.simple_paused(Call::exit("Run").with_data(slot.value))
                    .await
            }
            State::Wait => log.simple_paused(Call::exit("Wait")).await,
            State::Over => Ok(()),
        }
    }

    async fn state_completion<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut State,
        log: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, Fault> {
        match state {
            State::Run(slot) => {
                log.simple_paused(Call::completion("Run").with_data(slot.value))
                    .await?;

                if log.event.bits & GUARD_B == 0 {
                    return Ok(Unhandled);
                }

                slot.value += 2;

                Ok(Transition(
                    Target::state(State::Wait).with(Effect::Completed),
                ))
            }
            State::Wait => {
                log.simple_paused(Call::completion("Wait")).await?;

                match log.event.kind == GO && log.event.bits & GUARD_C != 0 {
                    true => Ok(Transition(Target::state(State::Idle).with(Effect::Wake))),
                    false => Ok(Unhandled),
                }
            }
            State::Idle | State::Over => Ok(Unhandled),
        }
    }

    async fn effect<'ctx, 'data: 'ctx>(
        &mut self,
        effect: Effect,
        log: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Fault> {
        log.simple_paused(Call::effect(effect.name())).await
    }

    async fn choice<'ctx, 'data: 'ctx>(
        &mut self,
        choice: Never,
        _log: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Target<Self>, Fault> {
        match choice {}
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
            State::Run(slot) => ("Run", Some(slot.value)),
            State::Wait => ("Wait", None),
            State::Over => ("Over", None),
        }
    }

    fn state(leaf: Name, data: Option<u32>) -> State {
        match (leaf, data) {
            ("Idle", None) => State::Idle,
            ("Run", Some(value)) => State::Run(Slot::entered("Run", value)),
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
