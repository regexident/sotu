//! The parent of the `composition` fixture as machines that `#[state_machine]`
//! generates for the awaitable engine.
//!
//! The parents have the states and the transitions of the parents in
//! "generated.rs", and they run the awaitable children. Every function except
//! the functions of the final states is an `async fn`. Each call writes its
//! entry to the trace, then suspends as often as the step asks, and then fails
//! if the step selects the call.

use sotu::prelude::*;

use super::description::description;
use super::gadget::awaitable::{self as gadget, Gadget};
use super::mini::awaitable::{self as mini, Mini};
use super::nest::awaitable::{self as nest, Nest};
use super::{
    CLUSTER, Effect, G_CLASH, G_HOLD, G_NOTE, G_REACH, GO_ALPHA, GO_BETA, GO_DELTA, GO_GAMMA,
    GadgetEntry, GadgetExit, HOME, KINDS, MiniExit, N_NOTE, NestEntry, NestExit, PING, RECALL,
    SETTLE, VIA_ALPHA, VIA_BETA, VIA_DELTA, VIA_GAMMA, alpha_entry, beta_entry, delta_entry,
    gamma_entry,
};
use crate::harness::{Fault, GUARD_A, GUARD_B, GUARD_C, GUARD_D, Input, Log};
use crate::model::{Call, Configuration, Description, Name};
use crate::subject::{Fixture, child_leaf, configuration_of};

/// Returns the configuration that has the submachine state `name` with the
/// configuration `inside` of its child.
fn nested(description: &Description, name: Name, inside: Configuration) -> Configuration {
    Configuration {
        inside: Some(Box::new(inside)),
        ..configuration_of(description, name, None)
    }
}

/// Writes the module `$module` with a parent. The parent has the keys `$key` in
/// its attribute and the functions `$recovery` in its block, and its
/// description has a recovery function if `$recovers` is `true`.
macro_rules! composition {
    ($module:ident, $recovers:literal, [$($key:tt)*], [$($recovery:item)*]) => {
        pub mod $module {
            use super::*;

            /// The parent. It owns one child for each submachine state.
            pub(crate) struct Parent {
                alpha: sotu::Submachine<Gadget>,
                beta: sotu::Submachine<Gadget>,
                gamma: sotu::Submachine<Mini>,
                delta: sotu::Submachine<Nest>,
            }

            #[state_machine(
                initial = Target::from(State::Idle).with(Effect::Start),
                event = input: Input,
                context = log: Log,
                effect = Effect,
                error = Fault,
                visibility = pub(crate),
                $($key)*
            )]
            impl Parent {
                #[state(entry = enter_idle, exit = leave_idle)]
                async fn idle(input: &Input, log: &mut Log) -> Result<Outcome<Self>, Fault> {
                    log.simple_paused(Call::event("Idle")).await?;

                    Ok(match input.kind {
                        GO_ALPHA => Transition(State::alpha().with(Effect::Taken)),
                        GO_BETA => Transition(State::beta().with(Effect::Taken)),
                        GO_GAMMA => Transition(State::gamma().with(Effect::Taken)),
                        GO_DELTA => Transition(State::delta().with(Effect::Taken)),
                        VIA_DELTA => Transition(
                            State::delta_via(delta_entry(input.bits)).with(Effect::Taken),
                        ),
                        VIA_ALPHA => Transition(
                            State::alpha_via(alpha_entry(input.bits)).with(Effect::Taken),
                        ),
                        VIA_BETA => Transition(
                            State::beta_via(beta_entry(input.bits)).with(Effect::Taken),
                        ),
                        VIA_GAMMA => Transition(
                            State::gamma_via(gamma_entry(input.bits)).with(Effect::Taken),
                        ),
                        CLUSTER => {
                            Transition(Target::from(CompositeState::Group).with(Effect::Taken))
                        }
                        RECALL => Transition(
                            Target::history(CompositeState::Group).with(Effect::Taken),
                        ),
                        PING => Handled,
                        _ => Unhandled,
                    })
                }

                #[composite_state(
                    initial = Target::from(State::Held).with(Effect::GroupInitial),
                    entry = enter_group,
                    exit = leave_group,
                    history = shallow,
                )]
                async fn group(input: &Input, log: &mut Log) -> Result<Outcome<Self>, Fault> {
                    log.composite_paused(Call::event("Group")).await?;

                    Ok(match input.kind {
                        HOME => Transition(Target::from(State::Idle).with(Effect::Left)),
                        GO_BETA => Transition(State::beta().with(Effect::Taken)),
                        GO_GAMMA => Transition(State::gamma().with(Effect::Taken)),
                        VIA_BETA => Transition(
                            State::beta_via(beta_entry(input.bits)).with(Effect::Taken),
                        ),
                        SETTLE => LocalTransition(Target::from(State::Held).with(Effect::Taken)),
                        PING if input.bits & GUARD_B != 0 => Handled,
                        _ => Unhandled,
                    })
                }

                #[state(parent = group, entry = enter_held, exit = leave_held)]
                async fn held(input: &Input, log: &mut Log) -> Result<Outcome<Self>, Fault> {
                    log.simple_paused(Call::event("Held")).await?;

                    Ok(match input.kind {
                        GO_ALPHA => Transition(State::alpha().with(Effect::Taken)),
                        VIA_ALPHA => Transition(
                            State::alpha_via(alpha_entry(input.bits)).with(Effect::Taken),
                        ),
                        PING if input.bits & GUARD_A != 0 => Handled,
                        _ => Unhandled,
                    })
                }

                #[submachine_state(
                    machine = Gadget,
                    field = alpha,
                    parent = group,
                    entry = enter_alpha,
                    exit = leave_alpha,
                    exit_point = land_alpha,
                )]
                async fn alpha(input: &Input, log: &mut Log) -> Result<Outcome<Self>, Fault> {
                    log.simple_paused(Call::event("Alpha")).await?;

                    Ok(match input.kind {
                        G_NOTE => Handled,
                        G_HOLD => Defer,
                        G_CLASH => Transition(Target::from(State::Held).with(Effect::Taken)),
                        _ => Unhandled,
                    })
                }

                #[submachine_state(
                    machine = Gadget,
                    field = beta,
                    entry = enter_beta,
                    exit = leave_beta,
                    completion = complete_beta,
                    exit_point = land_beta,
                )]
                async fn beta(input: &Input, log: &mut Log) -> Result<Outcome<Self>, Fault> {
                    log.simple_paused(Call::event("Beta")).await?;

                    Ok(match input.kind {
                        G_NOTE if input.bits & GUARD_A != 0 => Handled,
                        HOME => Transition(Target::from(State::Idle).with(Effect::Left)),
                        CLUSTER => {
                            Transition(Target::from(CompositeState::Group).with(Effect::Taken))
                        }
                        G_REACH => Transition(
                            Target::history(CompositeState::Group).with(Effect::Taken),
                        ),
                        _ => Unhandled,
                    })
                }

                #[submachine_state(
                    machine = Mini,
                    field = gamma,
                    entry = enter_gamma,
                    exit = leave_gamma,
                    completion = complete_gamma,
                    exit_point = land_gamma,
                )]
                async fn gamma(input: &Input, log: &mut Log) -> Result<Outcome<Self>, Fault> {
                    log.simple_paused(Call::event("Gamma")).await?;

                    Ok(match input.kind {
                        RECALL => Transition(
                            Target::history(CompositeState::Group).with(Effect::Taken),
                        ),
                        PING => Handled,
                        _ => Unhandled,
                    })
                }

                #[submachine_state(
                    machine = Nest,
                    field = delta,
                    entry = enter_delta,
                    exit = leave_delta,
                    exit_point = land_delta,
                )]
                async fn delta(input: &Input, log: &mut Log) -> Result<Outcome<Self>, Fault> {
                    log.simple_paused(Call::event("Delta")).await?;

                    Ok(match input.kind {
                        HOME => Transition(Target::from(State::Idle).with(Effect::Left)),
                        N_NOTE => Handled,
                        _ => Unhandled,
                    })
                }

                async fn enter_idle(log: &mut Log) -> Result<(), Fault> {
                    log.simple_paused(Call::entry("Idle")).await
                }

                async fn leave_idle(log: &mut Log) -> Result<(), Fault> {
                    log.simple_paused(Call::exit("Idle")).await
                }

                async fn enter_group(log: &mut Log) -> Result<(), Fault> {
                    log.composite_paused(Call::entry("Group")).await
                }

                async fn leave_group(log: &mut Log) -> Result<(), Fault> {
                    log.composite_paused(Call::exit("Group")).await
                }

                async fn enter_held(log: &mut Log) -> Result<(), Fault> {
                    log.simple_paused(Call::entry("Held")).await
                }

                async fn leave_held(log: &mut Log) -> Result<(), Fault> {
                    log.simple_paused(Call::exit("Held")).await
                }

                async fn enter_alpha(log: &mut Log) -> Result<(), Fault> {
                    log.simple_paused(Call::entry("Alpha")).await
                }

                async fn leave_alpha(log: &mut Log) -> Result<(), Fault> {
                    log.simple_paused(Call::exit("Alpha")).await
                }

                async fn enter_beta(log: &mut Log) -> Result<(), Fault> {
                    log.simple_paused(Call::entry("Beta")).await
                }

                async fn leave_beta(log: &mut Log) -> Result<(), Fault> {
                    log.simple_paused(Call::exit("Beta")).await
                }

                async fn complete_beta(log: &mut Log) -> Result<Outcome<Self>, Fault> {
                    log.simple_paused(Call::completion("Beta")).await?;

                    match log.event.bits & GUARD_B != 0 {
                        true => Ok(Transition(Target::from(State::Idle).with(Effect::Completed))),
                        false => Ok(Unhandled),
                    }
                }

                async fn enter_gamma(log: &mut Log) -> Result<(), Fault> {
                    log.simple_paused(Call::entry("Gamma")).await
                }

                async fn leave_gamma(log: &mut Log) -> Result<(), Fault> {
                    log.simple_paused(Call::exit("Gamma")).await
                }

                async fn complete_gamma(log: &mut Log) -> Result<Outcome<Self>, Fault> {
                    log.simple_paused(Call::completion("Gamma")).await?;

                    Ok(Transition(Target::from(State::Idle).with(Effect::Completed)))
                }

                fn land_alpha(point: GadgetExit) -> Target<Self> {
                    match point {
                        GadgetExit::Done => Choice::AlphaDone.into(),
                        GadgetExit::Failed => Target::terminate().with(Effect::Continued),
                        GadgetExit::Picked => Choice::AlphaPicked.into(),
                    }
                }

                fn land_beta(point: GadgetExit) -> Target<Self> {
                    match point {
                        GadgetExit::Done | GadgetExit::Picked => Choice::BetaDone.into(),
                        GadgetExit::Failed => Choice::BetaFailed.into(),
                    }
                }

                async fn enter_delta(log: &mut Log) -> Result<(), Fault> {
                    log.simple_paused(Call::entry("Delta")).await
                }

                async fn leave_delta(log: &mut Log) -> Result<(), Fault> {
                    log.simple_paused(Call::exit("Delta")).await
                }

                fn land_delta(point: NestExit) -> Target<Self> {
                    match point {
                        NestExit::Out => Choice::DeltaOut.into(),
                        NestExit::Chain => Choice::DeltaChain.into(),
                    }
                }

                fn land_gamma(point: MiniExit) -> Target<Self> {
                    match point {
                        MiniExit::Bye => Choice::GammaBye.into(),
                    }
                }

                #[choice]
                async fn alpha_done(log: &mut Log) -> Result<Target<Self>, Fault> {
                    log.simple_paused(Call::choice("AlphaDone")).await?;

                    let bits = log.event.bits;

                    Ok(if bits & GUARD_A != 0 {
                        Target::from(State::Held).with(Effect::Continued)
                    } else if bits & GUARD_B != 0 {
                        State::alpha().with(Effect::Continued)
                    } else if bits & GUARD_C != 0 {
                        Target::history(CompositeState::Group).with(Effect::Continued)
                    } else {
                        Target::from(State::Idle).with(Effect::Continued)
                    })
                }

                #[choice]
                async fn alpha_picked(log: &mut Log) -> Result<Target<Self>, Fault> {
                    log.simple_paused(Call::choice("AlphaPicked")).await?;

                    let bits = log.event.bits;

                    Ok(if bits & GUARD_A != 0 {
                        Target::from(State::Held).with(Effect::Continued)
                    } else if bits & GUARD_B != 0 {
                        Target::from(State::Idle).with(Effect::Continued)
                    } else {
                        Target::history(CompositeState::Group).with(Effect::Continued)
                    })
                }

                #[choice]
                async fn beta_done(log: &mut Log) -> Result<Target<Self>, Fault> {
                    log.simple_paused(Call::choice("BetaDone")).await?;

                    let bits = log.event.bits;

                    Ok(if bits & GUARD_A != 0 {
                        Target::from(State::Idle).with(Effect::Continued)
                    } else if bits & GUARD_B != 0 {
                        Target::from(CompositeState::Group).with(Effect::Continued)
                    } else {
                        State::beta().with(Effect::Continued)
                    })
                }

                #[choice]
                async fn beta_failed(log: &mut Log) -> Result<Target<Self>, Fault> {
                    log.simple_paused(Call::choice("BetaFailed")).await?;

                    Ok(match log.event.bits & GUARD_D != 0 {
                        true => Target::terminate().with(Effect::Continued),
                        false => Target::history(CompositeState::Group).with(Effect::Continued),
                    })
                }

                #[choice]
                async fn gamma_bye(log: &mut Log) -> Result<Target<Self>, Fault> {
                    log.simple_paused(Call::choice("GammaBye")).await?;

                    let bits = log.event.bits;

                    Ok(if bits & GUARD_A != 0 {
                        Target::from(State::Idle).with(Effect::Continued)
                    } else if bits & GUARD_C != 0 {
                        State::alpha_via(GadgetEntry::Recall).with(Effect::Continued)
                    } else {
                        State::gamma().with(Effect::Continued)
                    })
                }

                #[choice]
                async fn delta_out(log: &mut Log) -> Result<Target<Self>, Fault> {
                    log.simple_paused(Call::choice("DeltaOut")).await?;

                    let bits = log.event.bits;

                    Ok(if bits & GUARD_A != 0 {
                        Target::from(State::Idle).with(Effect::Continued)
                    } else if bits & GUARD_B != 0 {
                        State::delta_via(NestEntry::Deep).with(Effect::Continued)
                    } else {
                        State::delta().with(Effect::Continued)
                    })
                }

                #[choice]
                async fn delta_chain(log: &mut Log) -> Result<Target<Self>, Fault> {
                    log.simple_paused(Call::choice("DeltaChain")).await?;

                    Ok(match log.event.bits & GUARD_D != 0 {
                        true => Target::terminate().with(Effect::Continued),
                        false => Target::history(CompositeState::Group).with(Effect::Continued),
                    })
                }

                #[effect]
                async fn apply(effect: Effect, log: &mut Log) -> Result<(), Fault> {
                    log.simple_paused(Call::effect(effect.name())).await
                }

                $($recovery)*
            }

            impl Fixture for Parent {
                const KINDS: u32 = KINDS;
                const CHOICES: bool = true;

                fn new() -> Self {
                    Self {
                        alpha: sotu::Submachine::new(Gadget),
                        beta: sotu::Submachine::new(Gadget),
                        gamma: sotu::Submachine::new(Mini),
                        delta: sotu::Submachine::default(),
                    }
                }

                fn description() -> Description {
                    description($recovers)
                }

                fn leaf(state: &State) -> (Name, Option<u32>) {
                    match state {
                        State::Idle => ("Idle", None),
                        State::Held => ("Held", None),
                        State::Alpha => ("Alpha", None),
                        State::Beta => ("Beta", None),
                        State::Gamma => ("Gamma", None),
                        State::Delta => ("Delta", None),
                    }
                }

                fn state(leaf: Name, data: Option<u32>) -> State {
                    match (leaf, data) {
                        ("Idle", None) => State::Idle,
                        ("Held", None) => State::Held,
                        _ => panic!("the fixture has no state `{leaf}` with the data {data:?}"),
                    }
                }

                fn configuration(&self, description: &Description, state: &State) -> Configuration {
                    match state {
                        State::Alpha => nested(
                            description,
                            "Alpha",
                            gadget::configuration(child_leaf(&self.alpha)),
                        ),
                        State::Beta => nested(
                            description,
                            "Beta",
                            gadget::configuration(child_leaf(&self.beta)),
                        ),
                        State::Gamma => nested(
                            description,
                            "Gamma",
                            mini::configuration(child_leaf(&self.gamma)),
                        ),
                        State::Delta => nested(
                            description,
                            "Delta",
                            nest::configuration(&self.delta, child_leaf(&self.delta)),
                        ),
                        State::Idle | State::Held => {
                            let (leaf, data) = Self::leaf(state);

                            configuration_of(description, leaf, data)
                        }
                    }
                }

                fn resumed(&mut self, configuration: &Configuration) -> State {
                    let Some(leaf) = configuration.active.last() else {
                        panic!("the configuration has no state");
                    };

                    match (leaf.name, configuration.inside.as_deref()) {
                        ("Alpha", Some(inside)) => {
                            self.alpha = sotu::Submachine::resume(Gadget, gadget::resumed(inside));

                            State::Alpha
                        }
                        ("Beta", Some(inside)) => {
                            self.beta = sotu::Submachine::resume(Gadget, gadget::resumed(inside));

                            State::Beta
                        }
                        ("Gamma", Some(inside)) => {
                            self.gamma = sotu::Submachine::resume(Mini, mini::resumed(inside));

                            State::Gamma
                        }
                        ("Delta", Some(inside)) => {
                            let mut nest = Nest::default();
                            let state = nest::resumed(&mut nest, inside);

                            self.delta = sotu::Submachine::resume(nest, state);

                            State::Delta
                        }
                        (name, _) => Self::state(name, leaf.data),
                    }
                }

                fn exit_point(exit_point: &Never) -> Name {
                    match *exit_point {}
                }
            }
        }
    };
}

composition!(plain, false, [], []);

composition!(
    recovering,
    true,
    [recovery = recover,],
    [
        async fn recover(_error: &Fault, log: &mut Log) -> Target<Self> {
            log.note_paused(Call::recovery()).await;

            Target::from(State::Idle).with(Effect::Recovered)
        }
    ]
);
