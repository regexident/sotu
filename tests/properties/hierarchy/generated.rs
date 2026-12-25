//! The `hierarchy` fixture as machines that `#[state_machine]` generates: a
//! plain and a recovering machine for each engine.
//!
//! The plain and the recovering machine differ in the key `recovery` and its
//! function only. A macro writes the code once for all four machines, so that
//! they cannot drift apart. No function of the blocking machines is `async`.
//! Every function of the awaitable machines except the functions of the final
//! states is an `async fn`. Each call of these functions writes its entry to the
//! trace, then suspends as often as the step asks, and then fails if the step
//! selects the call. The recovery function writes its entry and suspends, and it
//! cannot fail.

use sotu::prelude::*;

use super::description::description;
use super::{AGAIN, CLOSE, END, ENTER, Effect, Exit, HOLD, LEAVE, LOCAL, PING, SEAL, SWAP, UP};
use crate::harness::{
    Fault, GUARD_A, GUARD_B, GUARD_C, GUARD_D, Input, Log, Slot, awaitable_log, blocking_log,
};
use crate::model::{Call, Description, Name};
use crate::subject::Fixture;

/// Writes the module `$engine` with the plain and the recovering machine of one
/// engine. `$asynchronous` stands before each function that the engine calls,
/// and `$log_call` writes the calls of these functions to the trace.
///
/// The second rule writes the module `$module` with one of the two machines.
/// The machine has the keys `$key` in its attribute and the functions
/// `$recovery` in its block, and its description has a recovery function if
/// `$recovers` is `true`.
macro_rules! hierarchy {
    ($engine:ident, [$($asynchronous:ident)?], $log_call:ident) => {
        pub mod $engine {
            use super::*;

            hierarchy!(plain, [$($asynchronous)?], $log_call, false, [], []);

            hierarchy!(
                recovering,
                [$($asynchronous)?],
                $log_call,
                true,
                [recovery = recover,],
                [
                    $($asynchronous)? fn recover(_error: &Fault, log: &mut Log) -> Target<Self> {
                        $log_call!(log.note(Call::recovery()));

                        Target::from(State::Step {
                            slot: Slot::new("Step", 9),
                        })
                        .with(Effect::Recovered)
                    }
                ]
            );
        }
    };

    (
        $module:ident,
        [$($asynchronous:ident)?],
        $log_call:ident,
        $recovers:literal,
        [$($key:tt)*],
        [$($recovery:item)*]
    ) => {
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
                $($asynchronous)? fn idle(
                    input: &Input,
                    log: &mut Log,
                ) -> Result<Outcome<Self>, Fault> {
                    $log_call!(log.simple(Call::event("Idle")))?;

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
                $($asynchronous)? fn run(
                    input: &Input,
                    log: &mut Log,
                ) -> Result<Outcome<Self>, Fault> {
                    $log_call!(log.composite(Call::event("Run")))?;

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
                $($asynchronous)? fn work(
                    input: &Input,
                    log: &mut Log,
                ) -> Result<Outcome<Self>, Fault> {
                    $log_call!(log.composite(Call::event("Work")))?;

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
                $($asynchronous)? fn step(
                    input: &Input,
                    log: &mut Log,
                    slot: &mut Slot,
                ) -> Result<Outcome<Self>, Fault> {
                    $log_call!(log.simple(Call::event("Step").with_data(slot.value)))?;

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
                $($asynchronous)? fn pause(
                    input: &Input,
                    log: &mut Log,
                ) -> Result<Outcome<Self>, Fault> {
                    $log_call!(log.simple(Call::event("Pause")))?;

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

                #[state(
                    parent = run,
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
                        SWAP => Transition(Target::from(CompositeState::Work).with(Effect::Taken)),
                        _ => Unhandled,
                    })
                }

                #[final_state(parent = run)]
                fn closed() {}

                #[final_state]
                fn done() {}

                $($asynchronous)? fn enter_idle(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.simple(Call::entry("Idle")))
                }

                $($asynchronous)? fn leave_idle(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.simple(Call::exit("Idle")))
                }

                $($asynchronous)? fn enter_run(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.composite(Call::entry("Run")))
                }

                $($asynchronous)? fn leave_run(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.composite(Call::exit("Run")))
                }

                $($asynchronous)? fn complete_run(log: &mut Log) -> Result<Outcome<Self>, Fault> {
                    $log_call!(log.composite(Call::completion("Run")))?;

                    match log.event.bits & GUARD_D != 0 {
                        true => Ok(Transition(Target::from(State::Idle).with(Effect::Completed))),
                        false => Ok(Unhandled),
                    }
                }

                $($asynchronous)? fn enter_work(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.composite(Call::entry("Work")))
                }

                $($asynchronous)? fn leave_work(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.composite(Call::exit("Work")))
                }

                $($asynchronous)? fn complete_work(log: &mut Log) -> Result<Outcome<Self>, Fault> {
                    $log_call!(log.composite(Call::completion("Work")))?;

                    match log.event.bits & GUARD_C != 0 {
                        true => Ok(Transition(Target::from(State::Rest).with(Effect::Completed))),
                        false => Ok(Unhandled),
                    }
                }

                $($asynchronous)? fn enter_step(
                    log: &mut Log,
                    slot: &mut Slot,
                ) -> Result<(), Fault> {
                    slot.enter();

                    $log_call!(log.simple(Call::entry("Step").with_data(slot.value)))
                }

                $($asynchronous)? fn leave_step(log: &mut Log, slot: &Slot) -> Result<(), Fault> {
                    $log_call!(log.simple(Call::exit("Step").with_data(slot.value)))
                }

                $($asynchronous)? fn enter_pause(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.simple(Call::entry("Pause")))
                }

                $($asynchronous)? fn leave_pause(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.simple(Call::exit("Pause")))
                }

                $($asynchronous)? fn enter_rest(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.simple(Call::entry("Rest")))
                }

                $($asynchronous)? fn leave_rest(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.simple(Call::exit("Rest")))
                }

                $($asynchronous)? fn complete_rest(log: &mut Log) -> Result<Outcome<Self>, Fault> {
                    $log_call!(log.simple(Call::completion("Rest")))?;

                    match log.event.bits & (GUARD_A | GUARD_C) == GUARD_A | GUARD_C {
                        true => Ok(Transition(
                            Target::from(State::Pause).with(Effect::Completed),
                        )),
                        false => Ok(Unhandled),
                    }
                }

                #[effect]
                $($asynchronous)? fn apply(effect: Effect, log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.simple(Call::effect(effect.name())))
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

hierarchy!(blocking, [], blocking_log);

hierarchy!(awaitable, [async], awaitable_log);
