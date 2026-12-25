//! The child machine `Mini` of the `composition` fixture, generated for the
//! blocking engine.
//!
//! `Mini` has no recovery function, so a failure of a transition that it
//! selected reaches its parent. [`configuration`] and [`resumed`] convert
//! between the state of the child and the configuration of the model.

use sotu::prelude::*;

use super::description::mini as description;
use super::{
    Effect, M_END, M_LEAVE, M_NEXT, M_NOTE, M_PICK, M_RELAY, MiniEntry, MiniExit, MiniInput,
};
use crate::harness::{Fault, GUARD_A, GUARD_B, GUARD_C, Log};
use crate::model::{Call, Configuration};
use crate::subject::configuration_of;

/// Writes the module `$engine` with the child of one engine. `$asynchronous`
/// stands before each function that the engine calls.
macro_rules! mini {
    ($engine:ident, [$($asynchronous:ident)?]) => {
        pub mod $engine {
            use super::*;

            /// The child machine. It holds no data of its own.
            #[derive(Default, Debug)]
            pub(crate) struct Mini;

            #[state_machine(
                initial = Target::from(State::Bit).with(Effect::MiniStart),
                event = input: MiniInput,
                context = log: Log,
                effect = Effect,
                error = Fault,
                entry_point = MiniEntry,
                exit_point = MiniExit,
                visibility = pub(crate),
                derive(Clone, Debug),
            )]
            impl Mini {
                #[state(entry = enter_bit, exit = leave_bit)]
                $($asynchronous)? fn bit(
                    input: &MiniInput,
                    log: &mut Log,
                ) -> Result<Outcome<Self>, Fault> {
                    log.simple(Call::event("Bit"))?;

                    Ok(match input.0.kind {
                        M_NOTE if input.0.bits & GUARD_A != 0 => Handled,
                        M_NEXT => Transition(Target::from(State::Byte).with(Effect::Taken)),
                        M_END => Transition(Target::terminate().with(Effect::Taken)),
                        M_LEAVE => Transition(Target::exit(MiniExit::Bye).with(Effect::Quit)),
                        M_PICK => Transition(Target::from(Choice::Select).with(Effect::Taken)),
                        M_RELAY => Transition(Target::from(State::Bite).with(Effect::Taken)),
                        _ => Unhandled,
                    })
                }

                #[state(entry = enter_bite, exit = leave_bite, completion = complete_bite)]
                $($asynchronous)? fn bite(
                    input: &MiniInput,
                    log: &mut Log,
                ) -> Result<Outcome<Self>, Fault> {
                    log.simple(Call::event("Bite"))?;

                    Ok(match input.0.kind {
                        M_NEXT => Transition(Target::from(State::Over).with(Effect::Taken)),
                        _ => Unhandled,
                    })
                }

                #[state(entry = enter_byte, exit = leave_byte)]
                $($asynchronous)? fn byte(
                    input: &MiniInput,
                    log: &mut Log,
                ) -> Result<Outcome<Self>, Fault> {
                    log.simple(Call::event("Byte"))?;

                    Ok(match input.0.kind {
                        M_NEXT => Transition(Target::from(State::Over).with(Effect::Taken)),
                        M_LEAVE => Transition(Target::exit(MiniExit::Bye).with(Effect::Bailed)),
                        M_PICK => Transition(Target::from(Choice::Select).with(Effect::Taken)),
                        _ => Unhandled,
                    })
                }

                #[final_state]
                fn over() {}

                #[choice]
                $($asynchronous)? fn select(log: &mut Log) -> Result<Target<Self>, Fault> {
                    log.simple(Call::choice("Select"))?;

                    Ok(match log.event.bits & GUARD_C != 0 {
                        true => Target::exit(MiniExit::Bye).with(Effect::Picked),
                        false => Target::from(State::Byte).with(Effect::Taken),
                    })
                }

                $($asynchronous)? fn enter_bit(log: &mut Log) -> Result<(), Fault> {
                    log.simple(Call::entry("Bit"))
                }

                $($asynchronous)? fn leave_bit(log: &mut Log) -> Result<(), Fault> {
                    log.simple(Call::exit("Bit"))
                }

                $($asynchronous)? fn enter_bite(log: &mut Log) -> Result<(), Fault> {
                    log.simple(Call::entry("Bite"))
                }

                $($asynchronous)? fn leave_bite(log: &mut Log) -> Result<(), Fault> {
                    log.simple(Call::exit("Bite"))
                }

                $($asynchronous)? fn complete_bite(log: &mut Log) -> Result<Outcome<Self>, Fault> {
                    log.simple(Call::completion("Bite"))?;

                    Ok(match log.event.bits {
                        bits if bits & GUARD_B != 0 => {
                            Transition(Target::exit(MiniExit::Bye).with(Effect::Quit))
                        }
                        bits if bits & GUARD_A != 0 => {
                            Transition(Target::from(Choice::Select).with(Effect::Taken))
                        }
                        _ => Unhandled,
                    })
                }

                $($asynchronous)? fn enter_byte(log: &mut Log) -> Result<(), Fault> {
                    log.simple(Call::entry("Byte"))
                }

                $($asynchronous)? fn leave_byte(log: &mut Log) -> Result<(), Fault> {
                    log.simple(Call::exit("Byte"))
                }

                #[effect]
                $($asynchronous)? fn apply(effect: Effect, log: &mut Log) -> Result<(), Fault> {
                    log.simple(Call::effect(effect.name()))
                }

                #[entry_point]
                fn enter(entry: MiniEntry) -> Target<Self> {
                    match entry {
                        MiniEntry::Initial => Target::from(State::Bit).with(Effect::MiniStart),
                        MiniEntry::Skip => Target::from(State::Byte).with(Effect::Entered),
                        MiniEntry::Last => Target::from(State::Over).with(Effect::Entered),
                    }
                }
            }

            /// Returns the configuration of the child in `state`.
            pub(crate) fn configuration(state: &State) -> Configuration {
                let leaf = match state {
                    State::Bit => "Bit",
                    State::Bite => "Bite",
                    State::Byte => "Byte",
                    State::Over => "Over",
                };

                configuration_of(&description(), leaf, None)
            }

            /// Returns the state of the child that has the configuration `configuration`.
            ///
            /// # Panics
            ///
            /// Panics if the configuration names no state of the child.
            pub(crate) fn resumed(configuration: &Configuration) -> State {
                let Some(leaf) = configuration.active.last() else {
                    panic!("the configuration has no state");
                };

                match leaf.name {
                    "Bit" => State::Bit,
                    "Bite" => State::Bite,
                    "Byte" => State::Byte,
                    "Over" => State::Over,
                    name => panic!("the child has no state `{name}`"),
                }
            }

            #[cfg(test)]
            mod tests {
                use sotu::blocking::Uninitialized;

                use super::*;
                use crate::harness::{Input, discard_drops};

                fn event(kind: u32, bits: u32) -> MiniInput {
                    MiniInput(Input { kind, bits })
                }

                #[test]
                fn child_started_alone_moves_from_the_bit_to_the_byte_and_to_its_final_state() {
                    discard_drops();

                    let mut log = Log::default();
                    let mut machine = Uninitialized::new(Mini)
                        .try_init(&mut log)
                        .unwrap_or_else(|failure| panic!("the start failed: {:?}", failure.error));

                    assert_eq!(
                        log.finish(),
                        [Call::effect("MiniStart"), Call::entry("Bit")]
                    );

                    let response = machine.handle(event(M_NEXT, 0), &mut log);

                    assert!(matches!(response, Ok(sotu::Response::Transitioned)));
                    assert_eq!(
                        machine.state().map(configuration),
                        Some(configuration_of(&description(), "Byte", None))
                    );

                    let response = machine.handle(event(M_NEXT, 0), &mut log);

                    // A final state in the top region of a root machine ends the machine.
                    assert!(matches!(response, Ok(sotu::Response::Terminated)));
                    assert_eq!(
                        log.finish(),
                        [
                            Call::event("Bit"),
                            Call::exit("Bit"),
                            Call::effect("Taken"),
                            Call::entry("Byte"),
                            Call::event("Byte"),
                            Call::exit("Byte"),
                            Call::effect("Taken"),
                        ]
                    );
                    assert!(matches!(
                        machine.termination(),
                        Some(sotu::Termination::Completed)
                    ));
                }

                #[test]
                fn configuration_and_resumed_state_are_the_inverse_of_each_other_for_every_state() {
                    for name in ["Bit", "Bite", "Byte", "Over"] {
                        let expected = configuration_of(&description(), name, None);

                        assert_eq!(configuration(&resumed(&expected)), expected);
                    }
                }
            }
        }
    };
}

mini!(blocking, []);
