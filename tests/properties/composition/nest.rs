//! The child machine `Nest` of the `composition` fixture as machines that
//! `#[state_machine]` generates, one for each engine.
//!
//! A `Nest` runs a `Mini` in its submachine state `Bay`, so a parent that runs
//! a `Nest` has a submachine state in a submachine state. `Lobby` and the
//! continuation of `Bay` leave the `Nest` through its exit points. The functions
//! `configuration` and `resumed` of each module convert between the state of the
//! child and the configuration of the model.
//!
//! A macro writes the code once for both engines, so that the machines cannot
//! drift apart. The blocking machine runs the blocking `Mini`, and the awaitable
//! machine runs the awaitable `Mini`. No function of the blocking machine is
//! `async`. Every function of the awaitable machine except the functions of the
//! continuation and of the entry point is an `async fn`.

use sotu::prelude::*;

use super::description::nest as description;
use super::{
    Effect, MiniEntry, MiniExit, N_BACK, N_NOTE, N_QUIT, N_STEP, NestEntry, NestExit, NestInput,
};
use crate::harness::{Fault, GUARD_B, Log, awaitable_log, blocking_log};
use crate::model::{Call, Configuration};
use crate::subject::{child_leaf, configuration_of};

/// Writes the module `$engine` with the child of one engine. `$asynchronous`
/// stands before each function that the engine calls, and `$log_call` writes the
/// calls of these functions to the trace.
macro_rules! nest {
    ($engine:ident, [$($asynchronous:ident)?], $log_call:ident) => {
        pub mod $engine {
            use super::super::mini::$engine::{self as mini, Mini};
            use super::*;

            /// The child machine. It owns the `Mini` of its submachine state.
            #[derive(Default, Debug)]
            pub(crate) struct Nest {
                bay: sotu::Submachine<Mini>,
            }

            #[state_machine(
                initial = Target::from(State::Lobby).with(Effect::NestStart),
                event = input: NestInput,
                context = log: Log,
                effect = Effect,
                error = Fault,
                entry_point = NestEntry,
                exit_point = NestExit,
                visibility = pub(crate),
                derive(Clone),
            )]
            impl Nest {
                #[state(entry = enter_lobby, exit = leave_lobby)]
                $($asynchronous)? fn lobby(
                    input: &NestInput,
                    log: &mut Log,
                ) -> Result<Outcome<Self>, Fault> {
                    $log_call!(log.simple(Call::event("Lobby")))?;

                    Ok(match input.0.kind {
                        N_NOTE => Handled,
                        N_STEP => Transition(State::bay().with(Effect::Taken)),
                        N_QUIT => Transition(Target::exit(NestExit::Out).with(Effect::Quit)),
                        _ => Unhandled,
                    })
                }

                #[submachine_state(
                    machine = Mini,
                    field = bay,
                    entry = enter_bay,
                    exit = leave_bay,
                    completion = complete_bay,
                    exit_point = land_bay,
                )]
                $($asynchronous)? fn bay(
                    input: &NestInput,
                    log: &mut Log,
                ) -> Result<Outcome<Self>, Fault> {
                    $log_call!(log.simple(Call::event("Bay")))?;

                    Ok(match input.0.kind {
                        N_BACK => Transition(Target::from(State::Lobby).with(Effect::Taken)),
                        _ => Unhandled,
                    })
                }

                $($asynchronous)? fn enter_lobby(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.simple(Call::entry("Lobby")))
                }

                $($asynchronous)? fn leave_lobby(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.simple(Call::exit("Lobby")))
                }

                $($asynchronous)? fn enter_bay(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.simple(Call::entry("Bay")))
                }

                $($asynchronous)? fn leave_bay(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.submachine_exit(Call::exit("Bay")))
                }

                $($asynchronous)? fn complete_bay(log: &mut Log) -> Result<Outcome<Self>, Fault> {
                    $log_call!(log.simple(Call::completion("Bay")))?;

                    match log.event.bits & GUARD_B != 0 {
                        true => Ok(Transition(
                            Target::from(State::Lobby).with(Effect::Completed),
                        )),
                        false => Ok(Unhandled),
                    }
                }

                fn land_bay(point: MiniExit) -> Target<Self> {
                    match point {
                        MiniExit::Bye => Target::exit(NestExit::Chain).with(Effect::Continued),
                    }
                }

                #[effect]
                $($asynchronous)? fn apply(effect: Effect, log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.simple(Call::effect(effect.name())))
                }

                #[entry_point]
                fn enter(entry: NestEntry) -> Target<Self> {
                    match entry {
                        NestEntry::Initial => Target::from(State::Lobby).with(Effect::NestStart),
                        NestEntry::Lobby => Target::from(State::Lobby).with(Effect::Entered),
                        NestEntry::Bay => State::bay().with(Effect::Entered),
                        NestEntry::Deep => State::bay_via(MiniEntry::Skip).with(Effect::Entered),
                    }
                }
            }

            /// Returns the configuration of the child `machine` in `state`.
            pub(crate) fn configuration(machine: &Nest, state: &State) -> Configuration {
                match state {
                    State::Lobby => configuration_of(&description(), "Lobby", None),
                    State::Bay => Configuration {
                        inside: Some(Box::new(mini::configuration(child_leaf(&machine.bay)))),
                        ..configuration_of(&description(), "Bay", None)
                    },
                }
            }

            /// Returns the state of the child `machine` that has the configuration
            /// `configuration`, and gives the field of the submachine state of the child
            /// the state of its own child.
            ///
            /// # Panics
            ///
            /// Panics if the configuration names no state of the child.
            pub(crate) fn resumed(machine: &mut Nest, configuration: &Configuration) -> State {
                let Some(leaf) = configuration.active.last() else {
                    panic!("the configuration has no state");
                };

                match (leaf.name, configuration.inside.as_deref()) {
                    ("Lobby", None) => State::Lobby,
                    ("Bay", Some(inside)) => {
                        machine.bay = sotu::Submachine::resume(Mini, mini::resumed(inside));

                        State::Bay
                    }
                    (name, _) => panic!("the child has no state `{name}` with this configuration"),
                }
            }
        }
    };
}

nest!(blocking, [], blocking_log);

nest!(awaitable, [async], awaitable_log);
