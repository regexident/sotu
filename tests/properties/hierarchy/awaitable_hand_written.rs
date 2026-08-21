//! The `hierarchy` fixture as a machine that implements the awaitable traits of
//! the library by hand, with public items only.
//!
//! Each call writes its entry to the trace, then suspends as often as the step
//! asks, and then fails if the step selects the call.

use sotu::awaitable::Behavior;
use sotu::prelude::*;
use sotu::{CompositeNode, HistoryKind, StateKind, StateNode};

use super::description::description;
use super::{AGAIN, CLOSE, END, ENTER, Effect, Exit, HOLD, LEAVE, LOCAL, PING, SEAL, SWAP, UP};
use crate::harness::{Fault, GUARD_A, GUARD_B, GUARD_C, GUARD_D, Input, Log, Slot};
use crate::model::{Call, Description, Name};
use crate::subject::Fixture;

/// The machine. It holds no data of its own. It has a recovery function if
/// `RECOVERS` is `true`.
pub struct Hierarchy<const RECOVERS: bool>;

/// The simple and final states of the machine.
pub enum State {
    Idle,
    Step(Slot),
    Pause,
    Rest,
    Sealed,
    Closed,
    Done,
}

/// The composite states of the machine.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Composite {
    Run,
    Work,
}

impl<const RECOVERS: bool> Machine for Hierarchy<RECOVERS> {
    type State = State;
    type CompositeState = Composite;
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
        Target::composite(Composite::Run).with(Effect::Start)
    }

    fn entry_point(entry_point: Never) -> Target<Self> {
        match entry_point {}
    }

    fn choice_parent(choice: &Never) -> Option<Composite> {
        match *choice {}
    }
}

impl<const RECOVERS: bool> StateNode<Hierarchy<RECOVERS>> for State {
    fn parent(&self) -> Option<Composite> {
        match self {
            Self::Idle | Self::Done => None,
            Self::Step(_) | Self::Pause | Self::Sealed => Some(Composite::Work),
            Self::Rest | Self::Closed => Some(Composite::Run),
        }
    }

    fn kind(&self) -> StateKind {
        match self {
            Self::Sealed | Self::Closed | Self::Done => StateKind::Final,
            Self::Idle | Self::Step(_) | Self::Pause | Self::Rest => StateKind::Simple,
        }
    }
}

impl<const RECOVERS: bool> CompositeNode<Hierarchy<RECOVERS>> for Composite {
    fn parent(self) -> Option<Self> {
        match self {
            Self::Run => None,
            Self::Work => Some(Self::Run),
        }
    }

    fn initial(self) -> Target<Hierarchy<RECOVERS>> {
        match self {
            Self::Run => Target::composite(Self::Work).with(Effect::RunInitial),
            Self::Work => {
                Target::state(State::Step(Slot::new("Step", 1))).with(Effect::WorkInitial)
            }
        }
    }

    fn history(self) -> Option<HistoryKind> {
        None
    }

    fn history_default(self) -> Option<Target<Hierarchy<RECOVERS>>> {
        None
    }
}

impl<const RECOVERS: bool> Behavior for Hierarchy<RECOVERS> {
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
                    ENTER => Transition(
                        Target::state(State::Step(Slot::new("Step", event.bits)))
                            .with(Effect::Taken),
                    ),
                    PING => Handled,
                    HOLD => Defer,
                    END => Transition(Target::state(State::Done)),
                    _ => Unhandled,
                })
            }
            State::Step(slot) => {
                log.simple_paused(Call::event("Step").with_data(slot.value))
                    .await?;

                Ok(match event.kind {
                    SWAP => Transition(Target::state(State::Pause).with(Effect::Taken)),
                    UP => Transition(Target::composite(Composite::Work).with(Effect::Taken)),
                    PING if event.bits & GUARD_A != 0 => {
                        slot.value += 2;

                        Handled
                    }
                    END => Transition(Target::terminate().with(Effect::Taken)),
                    _ => Unhandled,
                })
            }
            State::Pause => {
                log.simple_paused(Call::event("Pause")).await?;

                Ok(match event.kind {
                    SWAP if event.bits & GUARD_B != 0 => Transition(
                        Target::state(State::Step(Slot::new("Step", event.bits)))
                            .with(Effect::Taken),
                    ),
                    SWAP => Transition(Target::state(State::Rest).with(Effect::Taken)),
                    UP => Transition(Target::composite(Composite::Run).with(Effect::Taken)),
                    END => Transition(Target::exit(Exit::Aborted).with(Effect::Taken)),
                    HOLD => Defer,
                    _ => Unhandled,
                })
            }
            State::Rest => {
                log.simple_paused(Call::event("Rest")).await?;

                Ok(match event.kind {
                    SWAP => Transition(Target::composite(Composite::Work).with(Effect::Taken)),
                    _ => Unhandled,
                })
            }
            // The engine offers each event to a final state, and the final
            // state leaves it unanswered without a call.
            State::Sealed | State::Closed | State::Done => Ok(Unhandled),
        }
    }

    async fn composite_event<'ctx, 'data: 'ctx>(
        &mut self,
        composite: Composite,
        event: &Input,
        log: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, Fault> {
        match composite {
            Composite::Run => {
                log.composite_paused(Call::event("Run")).await?;

                Ok(match event.kind {
                    LEAVE => Transition(Target::state(State::Idle).with(Effect::Left)),
                    PING if event.bits & GUARD_A == 0 => Handled,
                    LOCAL => LocalTransition(Target::state(State::Rest).with(Effect::Taken)),
                    AGAIN => Transition(Target::composite(Composite::Run).with(Effect::Taken)),
                    END => Transition(Target::exit(Exit::Finished).with(Effect::Taken)),
                    CLOSE => Transition(Target::state(State::Closed)),
                    _ => Unhandled,
                })
            }
            Composite::Work => {
                log.composite_paused(Call::event("Work")).await?;

                Ok(match event.kind {
                    LOCAL => LocalTransition(Target::state(State::Pause).with(Effect::Taken)),
                    SEAL => Transition(Target::state(State::Sealed)),
                    AGAIN if event.bits & GUARD_B != 0 => {
                        Transition(Target::composite(Composite::Work).with(Effect::Taken))
                    }
                    _ => Unhandled,
                })
            }
        }
    }

    async fn state_entry<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut State,
        log: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Fault> {
        match state {
            State::Idle => log.simple_paused(Call::entry("Idle")).await,
            State::Step(slot) => {
                slot.enter();

                log.simple_paused(Call::entry("Step").with_data(slot.value))
                    .await
            }
            State::Pause => log.simple_paused(Call::entry("Pause")).await,
            State::Rest => log.simple_paused(Call::entry("Rest")).await,
            State::Sealed | State::Closed | State::Done => Ok(()),
        }
    }

    async fn composite_entry<'ctx, 'data: 'ctx>(
        &mut self,
        composite: Composite,
        log: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Fault> {
        match composite {
            Composite::Run => log.composite_paused(Call::entry("Run")).await,
            Composite::Work => log.composite_paused(Call::entry("Work")).await,
        }
    }

    async fn state_exit<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut State,
        log: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Fault> {
        match state {
            State::Idle => log.simple_paused(Call::exit("Idle")).await,
            State::Step(slot) => {
                log.simple_paused(Call::exit("Step").with_data(slot.value))
                    .await
            }
            State::Pause => log.simple_paused(Call::exit("Pause")).await,
            State::Rest => log.simple_paused(Call::exit("Rest")).await,
            State::Sealed | State::Closed | State::Done => Ok(()),
        }
    }

    async fn composite_exit<'ctx, 'data: 'ctx>(
        &mut self,
        composite: Composite,
        log: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Fault> {
        match composite {
            Composite::Run => log.composite_paused(Call::exit("Run")).await,
            Composite::Work => log.composite_paused(Call::exit("Work")).await,
        }
    }

    async fn state_completion<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut State,
        log: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, Fault> {
        match state {
            State::Rest => {
                log.simple_paused(Call::completion("Rest")).await?;

                match log.event.bits & (GUARD_A | GUARD_C) == GUARD_A | GUARD_C {
                    true => Ok(Transition(
                        Target::state(State::Pause).with(Effect::Completed),
                    )),
                    false => Ok(Unhandled),
                }
            }
            State::Idle
            | State::Step(_)
            | State::Pause
            | State::Sealed
            | State::Closed
            | State::Done => Ok(Unhandled),
        }
    }

    async fn composite_completion<'ctx, 'data: 'ctx>(
        &mut self,
        composite: Composite,
        log: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, Fault> {
        match composite {
            Composite::Run => {
                log.composite_paused(Call::completion("Run")).await?;

                match log.event.bits & GUARD_D != 0 {
                    true => Ok(Transition(
                        Target::state(State::Idle).with(Effect::Completed),
                    )),
                    false => Ok(Unhandled),
                }
            }
            Composite::Work => {
                log.composite_paused(Call::completion("Work")).await?;

                match log.event.bits & GUARD_C != 0 {
                    true => Ok(Transition(
                        Target::state(State::Rest).with(Effect::Completed),
                    )),
                    false => Ok(Unhandled),
                }
            }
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

    async fn recovery<'ctx, 'data: 'ctx>(
        &mut self,
        _error: &Fault,
        log: &mut Self::Context<'ctx, 'data>,
    ) -> Option<Target<Self>> {
        if !RECOVERS {
            return None;
        }

        log.note_paused(Call::recovery()).await;

        Some(Target::state(State::Step(Slot::new("Step", 9))).with(Effect::Recovered))
    }
}

impl<const RECOVERS: bool> Fixture for Hierarchy<RECOVERS> {
    const KINDS: u32 = 11;

    fn new() -> Self {
        Self
    }

    fn description() -> Description {
        description(RECOVERS)
    }

    fn leaf(state: &State) -> (Name, Option<u32>) {
        match state {
            State::Idle => ("Idle", None),
            State::Step(slot) => ("Step", Some(slot.value)),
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
            ("Step", Some(value)) => State::Step(Slot::entered("Step", value)),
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
