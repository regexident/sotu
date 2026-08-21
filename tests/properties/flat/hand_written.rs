//! The `flat` fixture as a machine that implements the traits of the library by
//! hand, with public items only.

use sotu::blocking::Behavior;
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
    fn state_event(
        &mut self,
        state: &mut State,
        event: &Input,
        log: &mut Log,
    ) -> Result<Outcome<Self>, Fault> {
        match state {
            State::Idle => {
                log.simple(Call::event("Idle"))?;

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
                log.simple(Call::event("Run").with_data(slot.value))?;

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
                log.simple(Call::event("Wait"))?;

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

    fn composite_event(
        &mut self,
        composite: Never,
        _event: &Input,
        _log: &mut Log,
    ) -> Result<Outcome<Self>, Fault> {
        match composite {}
    }

    fn state_entry(&mut self, state: &mut State, log: &mut Log) -> Result<(), Fault> {
        match state {
            State::Idle => log.simple(Call::entry("Idle")),
            State::Run(slot) => {
                slot.enter();

                log.simple(Call::entry("Run").with_data(slot.value))
            }
            State::Wait => log.simple(Call::entry("Wait")),
            State::Over => Ok(()),
        }
    }

    fn state_exit(&mut self, state: &mut State, log: &mut Log) -> Result<(), Fault> {
        match state {
            State::Idle => log.simple(Call::exit("Idle")),
            State::Run(slot) => log.simple(Call::exit("Run").with_data(slot.value)),
            State::Wait => log.simple(Call::exit("Wait")),
            State::Over => Ok(()),
        }
    }

    fn state_completion(
        &mut self,
        state: &mut State,
        log: &mut Log,
    ) -> Result<Outcome<Self>, Fault> {
        match state {
            State::Run(slot) => {
                log.simple(Call::completion("Run").with_data(slot.value))?;

                if log.event.bits & GUARD_B == 0 {
                    return Ok(Unhandled);
                }

                slot.value += 2;

                Ok(Transition(
                    Target::state(State::Wait).with(Effect::Completed),
                ))
            }
            State::Wait => {
                log.simple(Call::completion("Wait"))?;

                match log.event.kind == GO && log.event.bits & GUARD_C != 0 {
                    true => Ok(Transition(Target::state(State::Idle).with(Effect::Wake))),
                    false => Ok(Unhandled),
                }
            }
            State::Idle | State::Over => Ok(Unhandled),
        }
    }

    fn effect(&mut self, effect: Effect, log: &mut Log) -> Result<(), Fault> {
        log.simple(Call::effect(effect.name()))
    }

    fn choice(&mut self, choice: Never, _log: &mut Log) -> Result<Target<Self>, Fault> {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Configuration, Failure, Response, Termination};
    use crate::subject::Subject;

    fn started() -> Subject<Cycle> {
        let (subject, step) = Subject::start();

        assert_eq!(step.result, Ok(()));
        assert_eq!(step.trace, [Call::effect("Boot"), Call::entry("Idle")]);

        subject
    }

    #[test]
    fn go_with_the_completion_guard_chains_from_run_to_wait_and_drops_the_data_after_the_exit() {
        let mut subject = started();

        let step = subject.send(Input {
            kind: GO,
            bits: GUARD_B,
        });

        assert_eq!(step.result, Ok(Response::Transitioned));
        assert_eq!(
            step.trace,
            [
                Call::event("Idle"),
                Call::exit("Idle"),
                Call::effect("Start"),
                Call::entry("Run").with_data(GUARD_B),
                Call::completion("Run").with_data(GUARD_B),
                Call::exit("Run").with_data(GUARD_B + 2),
                Call::dropped("Run", GUARD_B + 2),
                Call::effect("Completed"),
                Call::entry("Wait"),
                Call::completion("Wait"),
            ]
        );
        assert_eq!(subject.configuration(), Some(Configuration::of(&["Wait"])));
    }

    #[test]
    fn leave_in_idle_ends_the_machine_at_the_exit_point_after_the_effect() {
        let mut subject = started();

        let step = subject.send(Input {
            kind: LEAVE,
            bits: 0,
        });

        assert_eq!(step.result, Ok(Response::Terminated));
        assert_eq!(
            step.trace,
            [
                Call::event("Idle"),
                Call::exit("Idle"),
                Call::effect("Leave")
            ]
        );
        assert_eq!(subject.termination(), Some(Termination::Exited("Left")));
        assert_eq!(subject.configuration(), None);
    }

    #[test]
    fn failing_exit_of_run_poisons_the_machine_after_the_drop_of_its_data() {
        let mut subject = started();

        subject.send(Input {
            kind: GO,
            bits: GUARD_C,
        });

        let step = subject.send(Input {
            kind: PING,
            bits: crate::harness::FAIL_EXIT,
        });

        assert_eq!(
            step.result,
            Err(Failure::Execution {
                error: Call::exit("Run").with_data(GUARD_C),
                recovered: false,
            })
        );
        assert_eq!(
            step.trace,
            [
                Call::event("Run").with_data(GUARD_C),
                Call::exit("Run").with_data(GUARD_C),
                Call::dropped("Run", GUARD_C),
            ]
        );
        assert_eq!(subject.configuration(), None);
    }
}
