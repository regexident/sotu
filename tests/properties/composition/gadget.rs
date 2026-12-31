//! The child machine `Gadget` of the `composition` fixture as machines that
//! `#[state_machine]` generates, one for each engine.
//!
//! A parent that runs a `Gadget` in a submachine state sees the state of the
//! child in its own state. The functions `configuration` and `resumed` of each
//! module convert between this state and the configuration of the model.
//!
//! A macro writes the code once for both engines, so that the machines cannot
//! drift apart. No function of the blocking machine is `async`. Every function
//! of the awaitable machine except the functions of the final states and the
//! entry point function is an `async fn`. Each call of these functions writes
//! its entry to the trace, then suspends as often as the step asks, and then
//! fails if the step selects the call. The recovery function writes its entry
//! and suspends, and it cannot fail.

use sotu::prelude::*;

use super::description::gadget as description;
use super::{
    Effect, G_BAIL, G_CHUTE, G_CLASH, G_FINISH, G_HOLD, G_NOTE, G_PICK, G_QUIT, G_REACH, G_STEP,
    G_STOP, GadgetEntry, GadgetExit, GadgetInput,
};
use crate::harness::{
    Fault, GUARD_A, GUARD_B, GUARD_C, GUARD_D, Log, Slot, awaitable_log, awaitable_run,
    blocking_log, blocking_run,
};
use crate::model::{Call, Configuration, Name};
use crate::subject::configuration_of;

/// Writes the module `$engine` with the child of one engine. `$asynchronous`
/// stands before each function that the engine calls, and `$log_call` writes
/// the calls of these functions to the trace.
///
/// The tests of the module run each call of the engine with `$run`. The first
/// test asks each function of the child to suspend `$pauses` times during the
/// start of the child, and it expects that the start returns `Pending`
/// `$start_pending` times. No other call of the tests suspends.
macro_rules! gadget {
    (
        $engine:ident,
        [$($asynchronous:ident)?],
        $log_call:ident,
        $run:ident,
        $pauses:literal,
        $start_pending:literal
    ) => {
        pub mod $engine {
            use super::*;

            /// The child machine. It holds no data of its own.
            #[derive(Default, Debug)]
            pub(crate) struct Gadget;

            #[state_machine(
                initial = Target::from(CompositeState::Region).with(Effect::GadgetStart),
                event = input: GadgetInput,
                context = log: Log,
                effect = Effect,
                error = Fault,
                recovery = recover,
                entry_point = GadgetEntry,
                exit_point = GadgetExit,
                visibility = pub(crate),
            )]
            impl Gadget {
                #[composite_state(
                    initial = Target::from(State::Leaf {
                        slot: Slot::new("Leaf", 3),
                    })
                    .with(Effect::RegionInitial),
                    entry = enter_region,
                    exit = leave_region,
                    completion = complete_region,
                    history = shallow,
                )]
                $($asynchronous)? fn region(
                    input: &GadgetInput,
                    log: &mut Log,
                ) -> Result<Outcome<Self>, Fault> {
                    $log_call!(log.composite(Call::event("Region")))?;

                    Ok(match input.0.kind {
                        G_CLASH => {
                            Transition(Target::from(CompositeState::Region).with(Effect::Taken))
                        }
                        G_STOP => Transition(Target::from(State::Rest).with(Effect::Left)),
                        G_BAIL => Transition(Target::exit(GadgetExit::Failed).with(Effect::Bailed)),
                        _ => Unhandled,
                    })
                }

                #[state(parent = region, entry = enter_leaf, exit = leave_leaf)]
                $($asynchronous)? fn leaf(
                    input: &GadgetInput,
                    log: &mut Log,
                    slot: &mut Slot,
                ) -> Result<Outcome<Self>, Fault> {
                    $log_call!(log.simple(Call::event("Leaf").with_data(slot.value)))?;

                    Ok(match input.0.kind {
                        G_NOTE => Handled,
                        G_STEP => Transition(Target::from(State::Side).with(Effect::Taken)),
                        G_FINISH => Transition(Target::from(State::Finished).with(Effect::Taken)),
                        G_QUIT => Transition(Target::exit(GadgetExit::Done).with(Effect::Quit)),
                        G_PICK => Transition(Target::from(Choice::Pick).with(Effect::Taken)),
                        G_CHUTE => {
                            Transition(Target::from(CompositeState::Chute).with(Effect::Taken))
                        }
                        _ => Unhandled,
                    })
                }

                #[composite_state(
                    parent = region,
                    initial = Target::exit(GadgetExit::Done).with(Effect::Quit),
                )]
                $($asynchronous)? fn chute() -> Outcome<Self> {
                    Unhandled
                }

                #[state(parent = region, entry = enter_side, exit = leave_side)]
                $($asynchronous)? fn side(
                    input: &GadgetInput,
                    log: &mut Log,
                ) -> Result<Outcome<Self>, Fault> {
                    $log_call!(log.simple(Call::event("Side")))?;

                    Ok(match input.0.kind {
                        G_NOTE if input.0.bits & GUARD_A != 0 => Handled,
                        G_STEP => Transition(
                            Target::from(State::Leaf {
                                slot: Slot::new("Leaf", input.0.bits),
                            })
                            .with(Effect::Taken),
                        ),
                        G_FINISH => Transition(Target::from(State::Sealed).with(Effect::Taken)),
                        G_STOP => Transition(Target::terminate().with(Effect::Taken)),
                        G_QUIT => Transition(Target::exit(GadgetExit::Failed).with(Effect::Bailed)),
                        G_PICK => Transition(Target::from(Choice::Pick).with(Effect::Taken)),
                        _ => Unhandled,
                    })
                }

                #[final_state(parent = region)]
                fn sealed() {}

                #[state(entry = enter_rest, exit = leave_rest, completion = complete_rest)]
                $($asynchronous)? fn rest(
                    input: &GadgetInput,
                    log: &mut Log,
                ) -> Result<Outcome<Self>, Fault> {
                    $log_call!(log.simple(Call::event("Rest")))?;

                    Ok(match input.0.kind {
                        G_STEP => {
                            Transition(Target::from(CompositeState::Region).with(Effect::Taken))
                        }
                        G_FINISH => Transition(Target::from(State::Finished)),
                        G_QUIT => Transition(Target::exit(GadgetExit::Done).with(Effect::Quit)),
                        G_HOLD => Defer,
                        G_REACH => {
                            Transition(Target::history(CompositeState::Region).with(Effect::Taken))
                        }
                        _ => Unhandled,
                    })
                }

                #[final_state]
                fn finished() {}

                #[choice(parent = region)]
                $($asynchronous)? fn pick(log: &mut Log) -> Result<Target<Self>, Fault> {
                    $log_call!(log.simple(Call::choice("Pick")))?;

                    let bits = log.event.bits;

                    Ok(if bits & (GUARD_C | GUARD_D) == GUARD_C | GUARD_D {
                        Target::exit(GadgetExit::Failed).with(Effect::Picked)
                    } else if bits & GUARD_C != 0 {
                        Target::exit(GadgetExit::Picked).with(Effect::Picked)
                    } else {
                        Target::from(State::Side).with(Effect::Taken)
                    })
                }

                $($asynchronous)? fn enter_region(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.composite(Call::entry("Region")))
                }

                $($asynchronous)? fn leave_region(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.composite(Call::exit("Region")))
                }

                $($asynchronous)? fn complete_region(
                    log: &mut Log,
                ) -> Result<Outcome<Self>, Fault> {
                    $log_call!(log.composite(Call::completion("Region")))?;

                    match log.event.bits & GUARD_D != 0 {
                        true => Ok(Transition(
                            Target::from(State::Rest).with(Effect::Completed),
                        )),
                        false => Ok(Unhandled),
                    }
                }

                $($asynchronous)? fn enter_leaf(
                    log: &mut Log,
                    slot: &mut Slot,
                ) -> Result<(), Fault> {
                    slot.enter();

                    $log_call!(log.simple(Call::entry("Leaf").with_data(slot.value)))
                }

                $($asynchronous)? fn leave_leaf(log: &mut Log, slot: &Slot) -> Result<(), Fault> {
                    $log_call!(log.simple(Call::exit("Leaf").with_data(slot.value)))
                }

                $($asynchronous)? fn enter_side(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.simple(Call::entry("Side")))
                }

                $($asynchronous)? fn leave_side(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.simple(Call::exit("Side")))
                }

                $($asynchronous)? fn enter_rest(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.simple(Call::entry("Rest")))
                }

                $($asynchronous)? fn leave_rest(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.simple(Call::exit("Rest")))
                }

                $($asynchronous)? fn complete_rest(log: &mut Log) -> Result<Outcome<Self>, Fault> {
                    $log_call!(log.simple(Call::completion("Rest")))?;

                    let bits = log.event.bits;

                    Ok(if bits & GUARD_B != 0 {
                        Transition(Target::from(State::Finished).with(Effect::Completed))
                    } else if bits & (GUARD_A | GUARD_C) == GUARD_A | GUARD_C {
                        Transition(Target::exit(GadgetExit::Done).with(Effect::Quit))
                    } else {
                        Unhandled
                    })
                }

                #[effect]
                $($asynchronous)? fn apply(effect: Effect, log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.simple(Call::effect(effect.name())))
                }

                $($asynchronous)? fn recover(_error: &Fault, log: &mut Log) -> Target<Self> {
                    $log_call!(log.note(Call::recovery()));

                    Target::from(State::Rest).with(Effect::Recovered)
                }

                #[entry_point]
                fn enter(entry: GadgetEntry) -> Target<Self> {
                    match entry {
                        GadgetEntry::Initial => {
                            Target::from(CompositeState::Region).with(Effect::GadgetStart)
                        }
                        GadgetEntry::Inside => Target::from(State::Leaf {
                            slot: Slot::new("Leaf", 7),
                        })
                        .with(Effect::Entered),
                        GadgetEntry::Region => {
                            Target::from(CompositeState::Region).with(Effect::Entered)
                        }
                        GadgetEntry::Recall => {
                            Target::history(CompositeState::Region).with(Effect::Entered)
                        }
                        GadgetEntry::Parked => Target::from(State::Rest).with(Effect::Entered),
                        GadgetEntry::Done => Target::from(State::Finished).with(Effect::Entered),
                        GadgetEntry::Leave => Target::exit(GadgetExit::Done).with(Effect::Quit),
                        GadgetEntry::Abort => Target::exit(GadgetExit::Failed).with(Effect::Bailed),
                    }
                }
            }

            /// Returns the configuration of the child in `state`.
            pub(crate) fn configuration(state: &State) -> Configuration {
                let (leaf, data): (Name, Option<u32>) = match state {
                    State::Leaf { slot } => ("Leaf", Some(slot.value)),
                    State::Side => ("Side", None),
                    State::Sealed => ("Sealed", None),
                    State::Rest => ("Rest", None),
                    State::Finished => ("Finished", None),
                };

                configuration_of(&description(), leaf, data)
            }

            /// Returns the state of the child that has the configuration `configuration`.
            ///
            /// # Panics
            ///
            /// Panics if the configuration names no state of the child, or gives data to a
            /// state that has none.
            pub(crate) fn resumed(configuration: &Configuration) -> State {
                let Some(leaf) = configuration.active.last() else {
                    panic!("the configuration has no state");
                };

                match (leaf.name, leaf.data) {
                    ("Leaf", Some(value)) => State::Leaf {
                        slot: Slot::entered("Leaf", value),
                    },
                    ("Side", None) => State::Side,
                    ("Sealed", None) => State::Sealed,
                    ("Rest", None) => State::Rest,
                    ("Finished", None) => State::Finished,
                    (name, data) => {
                        panic!("the child has no state `{name}` with the data {data:?}")
                    }
                }
            }

            #[cfg(test)]
            mod tests {
                use sotu::$engine::Uninitialized;

                use super::*;
                use crate::harness::{Input, discard_drops};

                fn event(kind: u32, bits: u32) -> GadgetInput {
                    GadgetInput(Input { kind, bits })
                }

                #[test]
                fn child_started_alone_enters_the_leaf_of_its_region_with_the_fixed_data() {
                    discard_drops();

                    let mut log = Log::default();

                    log.set_pauses($pauses);

                    let (result, pending) = $run!(Uninitialized::new(Gadget).try_init(&mut log));
                    let machine = result
                        .unwrap_or_else(|failure| panic!("the start failed: {:?}", failure.error));

                    assert_eq!(
                        log.finish(),
                        [
                            Call::effect("GadgetStart"),
                            Call::entry("Region"),
                            Call::effect("RegionInitial"),
                            Call::entry("Leaf").with_data(3),
                        ]
                    );
                    assert_eq!(pending, $start_pending);
                    assert_eq!(
                        machine.state().map(configuration),
                        Some(configuration_of(&description(), "Leaf", Some(3)))
                    );
                }

                #[test]
                fn child_started_alone_leaves_the_leaf_for_the_side_and_drops_the_data_of_the_leaf()
                {
                    discard_drops();

                    let mut log = Log::default();
                    let (result, _) = $run!(Uninitialized::new(Gadget).try_init(&mut log));
                    let mut machine = result
                        .unwrap_or_else(|failure| panic!("the start failed: {:?}", failure.error));

                    log.finish();
                    log.begin(
                        Input {
                            kind: G_STEP,
                            bits: 0,
                        },
                        0,
                    );

                    let (response, _) = $run!(machine.handle(event(G_STEP, 0), &mut log));

                    assert!(matches!(response, Ok(sotu::Response::Transitioned)));
                    assert_eq!(
                        log.finish(),
                        [
                            Call::event("Leaf").with_data(3),
                            Call::exit("Leaf").with_data(3),
                            Call::dropped("Leaf", 3),
                            Call::effect("Taken"),
                            Call::entry("Side"),
                        ]
                    );
                    assert_eq!(
                        machine.state().map(configuration),
                        Some(configuration_of(&description(), "Side", None))
                    );
                }

                #[test]
                fn configuration_and_resumed_state_are_the_inverse_of_each_other_for_every_state() {
                    let leaf = description();
                    let states = [
                        configuration_of(&leaf, "Leaf", Some(11)),
                        configuration_of(&leaf, "Side", None),
                        configuration_of(&leaf, "Sealed", None),
                        configuration_of(&leaf, "Rest", None),
                        configuration_of(&leaf, "Finished", None),
                    ];

                    for expected in states {
                        assert_eq!(configuration(&resumed(&expected)), expected);
                    }
                }
            }
        }
    };
}

// A blocking call cannot suspend. The start of the child calls four functions.
gadget!(blocking, [], blocking_log, blocking_run, 0, 0);

gadget!(awaitable, [async], awaitable_log, awaitable_run, 2, 8);
