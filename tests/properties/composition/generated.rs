//! The parent of the `composition` fixture as machines that `#[state_machine]`
//! generates: a plain and a recovering machine for each engine.
//!
//! The plain and the recovering machine differ in the key `recovery` and its
//! function only. A macro writes the code once for all four machines, so that
//! they cannot drift apart. The blocking machines run the blocking children, and
//! the awaitable machines run the awaitable children. No function of the
//! blocking machines is `async`. Every function of the awaitable machines except
//! the functions of the continuations is an `async fn`. Each call of these
//! functions writes its entry to the trace, then suspends as often as the step
//! asks, and then fails if the step selects the call. The recovery function
//! writes its entry and suspends, and it cannot fail.

use sotu::prelude::*;

use super::description::description;
use super::{
    BetaMap, CLUSTER, Effect, G_CLASH, G_HOLD, G_NOTE, G_REACH, GO_ALPHA, GO_BETA, GO_DELTA,
    GO_EPSILON, GO_GAMMA, GO_ZETA, GadgetEntry, GadgetExit, HOME, KINDS, M_NOTE, MiniExit, N_NOTE,
    NestEntry, NestExit, PING, RECALL, REOPEN, SETTLE, VIA_ALPHA, VIA_BETA, VIA_DELTA, VIA_GAMMA,
    alpha_entry, beta_entry, delta_entry, gamma_entry,
};
use crate::harness::{
    Fault, GUARD_A, GUARD_B, GUARD_C, GUARD_D, Input, Log, awaitable_log, blocking_log,
};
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

/// Writes the module `$engine` with the plain and the recovering parent of one
/// engine. `$asynchronous` stands before each function that the engine calls,
/// and `$log_call` writes the calls of these functions to the trace.
///
/// The second rule writes the module `$module` with one of the two parents. The
/// parent has the keys `$key` in its attribute and the functions `$recovery` in
/// its block, and its description has a recovery function if `$recovers` is
/// `true`.
macro_rules! composition {
    ($engine:ident, [$($asynchronous:ident)?], $log_call:ident) => {
        pub mod $engine {
            use super::super::gadget::$engine::{self as gadget, Gadget};
            use super::super::mini::$engine::{self as mini, Mini};
            use super::super::nest::$engine::{self as nest, Nest};
            use super::*;

            composition!(plain, [$($asynchronous)?], $log_call, false, [], []);

            composition!(
                recovering,
                [$($asynchronous)?],
                $log_call,
                true,
                [recovery = recover,],
                [
                    $($asynchronous)? fn recover(_error: &Fault, log: &mut Log) -> Target<Self> {
                        $log_call!(log.note(Call::recovery()));

                        Target::from(State::Idle).with(Effect::Recovered)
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

            /// The parent. It owns one child for each submachine state.
            pub(crate) struct Parent {
                alpha: sotu::Submachine<Gadget>,
                beta: sotu::Submachine<Gadget>,
                gamma: sotu::Submachine<Mini>,
                delta: sotu::Submachine<Nest>,
                epsilon: sotu::Submachine<Gadget>,
                zeta: sotu::Submachine<Nest>,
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
                $($asynchronous)? fn idle(
                    input: &Input,
                    log: &mut Log,
                ) -> Result<Outcome<Self>, Fault> {
                    $log_call!(log.simple(Call::event("Idle")))?;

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
                        GO_EPSILON => Transition(State::epsilon().with(Effect::Taken)),
                        GO_ZETA => Transition(State::zeta().with(Effect::Taken)),
                        REOPEN | G_NOTE | M_NOTE | N_NOTE => Transition(
                            Target::history(CompositeState::Depot).with(Effect::Taken),
                        ),
                        _ => Unhandled,
                    })
                }

                #[composite_state(
                    initial = Target::from(State::Held).with(Effect::GroupInitial),
                    entry = enter_group,
                    exit = leave_group,
                    history = shallow,
                )]
                $($asynchronous)? fn group(
                    input: &Input,
                    log: &mut Log,
                ) -> Result<Outcome<Self>, Fault> {
                    $log_call!(log.composite(Call::event("Group")))?;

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
                $($asynchronous)? fn held(
                    input: &Input,
                    log: &mut Log,
                ) -> Result<Outcome<Self>, Fault> {
                    $log_call!(log.simple(Call::event("Held")))?;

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
                $($asynchronous)? fn alpha(
                    input: &Input,
                    log: &mut Log,
                ) -> Result<Outcome<Self>, Fault> {
                    $log_call!(log.simple(Call::event("Alpha")))?;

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
                    events = BetaMap,
                    entry = enter_beta,
                    exit = leave_beta,
                    completion = complete_beta,
                    exit_point = land_beta,
                )]
                $($asynchronous)? fn beta(
                    input: &Input,
                    log: &mut Log,
                ) -> Result<Outcome<Self>, Fault> {
                    $log_call!(log.simple(Call::event("Beta")))?;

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
                $($asynchronous)? fn gamma(
                    input: &Input,
                    log: &mut Log,
                ) -> Result<Outcome<Self>, Fault> {
                    $log_call!(log.simple(Call::event("Gamma")))?;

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
                $($asynchronous)? fn delta(
                    input: &Input,
                    log: &mut Log,
                ) -> Result<Outcome<Self>, Fault> {
                    $log_call!(log.simple(Call::event("Delta")))?;

                    Ok(match input.kind {
                        HOME => Transition(Target::from(State::Idle).with(Effect::Left)),
                        N_NOTE => Handled,
                        _ => Unhandled,
                    })
                }

                #[composite_state(
                    initial = Target::from(State::Epsilon).with(Effect::DepotInitial),
                    entry = enter_depot,
                    exit = leave_depot,
                    history = deep,
                )]
                $($asynchronous)? fn depot(
                    input: &Input,
                    log: &mut Log,
                ) -> Result<Outcome<Self>, Fault> {
                    $log_call!(log.composite(Call::event("Depot")))?;

                    Ok(match input.kind {
                        HOME | CLUSTER | PING => {
                            Transition(Target::from(State::Idle).with(Effect::Left))
                        }
                        GO_EPSILON => Transition(State::epsilon().with(Effect::Taken)),
                        GO_ZETA => Transition(State::zeta().with(Effect::Taken)),
                        _ => Unhandled,
                    })
                }

                #[submachine_state(
                    machine = Gadget,
                    field = epsilon,
                    parent = depot,
                    entry = enter_epsilon,
                    exit = leave_epsilon,
                    completion = complete_epsilon,
                    exit_point = land_epsilon,
                )]
                $($asynchronous)? fn epsilon(log: &mut Log) -> Result<Outcome<Self>, Fault> {
                    $log_call!(log.simple(Call::event("Epsilon")))?;

                    Ok(Unhandled)
                }

                #[submachine_state(
                    machine = Nest,
                    field = zeta,
                    parent = depot,
                    entry = enter_zeta,
                    exit = leave_zeta,
                    exit_point = land_zeta,
                )]
                $($asynchronous)? fn zeta(log: &mut Log) -> Result<Outcome<Self>, Fault> {
                    $log_call!(log.simple(Call::event("Zeta")))?;

                    Ok(Unhandled)
                }

                $($asynchronous)? fn enter_depot(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.composite(Call::entry("Depot")))
                }

                $($asynchronous)? fn leave_depot(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.composite(Call::exit("Depot")))
                }

                $($asynchronous)? fn enter_epsilon(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.simple(Call::entry("Epsilon")))
                }

                $($asynchronous)? fn leave_epsilon(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.submachine_exit(Call::exit("Epsilon")))
                }

                $($asynchronous)? fn complete_epsilon(
                    log: &mut Log,
                ) -> Result<Outcome<Self>, Fault> {
                    $log_call!(log.simple(Call::completion("Epsilon")))?;

                    match log.event.bits & (GUARD_B | GUARD_C) == (GUARD_B | GUARD_C) {
                        true => Ok(Transition(Target::from(State::Idle).with(Effect::Completed))),
                        false => Ok(Unhandled),
                    }
                }

                $($asynchronous)? fn enter_zeta(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.simple(Call::entry("Zeta")))
                }

                $($asynchronous)? fn leave_zeta(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.submachine_exit(Call::exit("Zeta")))
                }

                fn land_epsilon(point: GadgetExit) -> Target<Self> {
                    match point {
                        GadgetExit::Done => Choice::EpsilonDone.into(),
                        GadgetExit::Picked => Target::from(State::Idle).with(Effect::Continued),
                        GadgetExit::Failed => {
                            Target::history(CompositeState::Depot).with(Effect::Continued)
                        }
                    }
                }

                fn land_zeta(point: NestExit) -> Target<Self> {
                    match point {
                        NestExit::Out | NestExit::Chain => {
                            Target::from(State::Idle).with(Effect::Continued)
                        }
                    }
                }

                $($asynchronous)? fn enter_idle(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.simple(Call::entry("Idle")))
                }

                $($asynchronous)? fn leave_idle(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.simple(Call::exit("Idle")))
                }

                $($asynchronous)? fn enter_group(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.composite(Call::entry("Group")))
                }

                $($asynchronous)? fn leave_group(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.composite(Call::exit("Group")))
                }

                $($asynchronous)? fn enter_held(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.simple(Call::entry("Held")))
                }

                $($asynchronous)? fn leave_held(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.simple(Call::exit("Held")))
                }

                $($asynchronous)? fn enter_alpha(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.simple(Call::entry("Alpha")))
                }

                $($asynchronous)? fn leave_alpha(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.submachine_exit(Call::exit("Alpha")))
                }

                $($asynchronous)? fn enter_beta(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.simple(Call::entry("Beta")))
                }

                $($asynchronous)? fn leave_beta(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.submachine_exit(Call::exit("Beta")))
                }

                $($asynchronous)? fn complete_beta(log: &mut Log) -> Result<Outcome<Self>, Fault> {
                    $log_call!(log.simple(Call::completion("Beta")))?;

                    match log.event.bits & GUARD_B != 0 {
                        true => Ok(Transition(Target::from(State::Idle).with(Effect::Completed))),
                        false => Ok(Unhandled),
                    }
                }

                $($asynchronous)? fn enter_gamma(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.simple(Call::entry("Gamma")))
                }

                $($asynchronous)? fn leave_gamma(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.submachine_exit(Call::exit("Gamma")))
                }

                $($asynchronous)? fn complete_gamma(log: &mut Log) -> Result<Outcome<Self>, Fault> {
                    $log_call!(log.simple(Call::completion("Gamma")))?;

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

                $($asynchronous)? fn enter_delta(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.simple(Call::entry("Delta")))
                }

                $($asynchronous)? fn leave_delta(log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.submachine_exit(Call::exit("Delta")))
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
                $($asynchronous)? fn alpha_done(log: &mut Log) -> Result<Target<Self>, Fault> {
                    $log_call!(log.simple(Call::choice("AlphaDone")))?;

                    let bits = log.event.bits;

                    Ok(if bits & GUARD_A != 0 {
                        Target::from(State::Held).with(Effect::Continued)
                    } else if bits & (GUARD_B | GUARD_D) == GUARD_B | GUARD_D {
                        State::alpha_via(GadgetEntry::Abort).with(Effect::Continued)
                    } else if bits & GUARD_B != 0 {
                        State::alpha().with(Effect::Continued)
                    } else if bits & GUARD_C != 0 {
                        Target::history(CompositeState::Group).with(Effect::Continued)
                    } else {
                        Target::from(State::Idle).with(Effect::Continued)
                    })
                }

                #[choice]
                $($asynchronous)? fn alpha_picked(log: &mut Log) -> Result<Target<Self>, Fault> {
                    $log_call!(log.simple(Call::choice("AlphaPicked")))?;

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
                $($asynchronous)? fn beta_done(log: &mut Log) -> Result<Target<Self>, Fault> {
                    $log_call!(log.simple(Call::choice("BetaDone")))?;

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
                $($asynchronous)? fn beta_failed(log: &mut Log) -> Result<Target<Self>, Fault> {
                    $log_call!(log.simple(Call::choice("BetaFailed")))?;

                    Ok(match log.event.bits & GUARD_D != 0 {
                        true => Target::terminate().with(Effect::Continued),
                        false => Target::history(CompositeState::Group).with(Effect::Continued),
                    })
                }

                #[choice]
                $($asynchronous)? fn gamma_bye(log: &mut Log) -> Result<Target<Self>, Fault> {
                    $log_call!(log.simple(Call::choice("GammaBye")))?;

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
                $($asynchronous)? fn delta_out(log: &mut Log) -> Result<Target<Self>, Fault> {
                    $log_call!(log.simple(Call::choice("DeltaOut")))?;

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
                $($asynchronous)? fn delta_chain(log: &mut Log) -> Result<Target<Self>, Fault> {
                    $log_call!(log.simple(Call::choice("DeltaChain")))?;

                    Ok(match log.event.bits & GUARD_D != 0 {
                        true => Target::terminate().with(Effect::Continued),
                        false => Target::history(CompositeState::Group).with(Effect::Continued),
                    })
                }

                #[choice]
                $($asynchronous)? fn epsilon_done(log: &mut Log) -> Result<Target<Self>, Fault> {
                    $log_call!(log.simple(Call::choice("EpsilonDone")))?;

                    Ok(Target::from(State::Idle).with(Effect::Continued))
                }

                #[effect]
                $($asynchronous)? fn apply(effect: Effect, log: &mut Log) -> Result<(), Fault> {
                    $log_call!(log.simple(Call::effect(effect.name())))
                }

                $($recovery)*
            }

            impl Fixture for Parent {
                const KINDS: u32 = KINDS;
                const CHOICES: bool = true;
                const SUBMACHINES: bool = true;

                fn new() -> Self {
                    Self {
                        alpha: sotu::Submachine::new(Gadget),
                        beta: sotu::Submachine::new(Gadget),
                        gamma: sotu::Submachine::new(Mini),
                        delta: sotu::Submachine::default(),
                        epsilon: sotu::Submachine::new(Gadget),
                        zeta: sotu::Submachine::default(),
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
                        State::Epsilon => ("Epsilon", None),
                        State::Zeta => ("Zeta", None),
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
                        State::Epsilon => nested(
                            description,
                            "Epsilon",
                            gadget::configuration(child_leaf(&self.epsilon)),
                        ),
                        State::Zeta => nested(
                            description,
                            "Zeta",
                            nest::configuration(&self.zeta, child_leaf(&self.zeta)),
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
                        ("Epsilon", Some(inside)) => {
                            self.epsilon =
                                sotu::Submachine::resume(Gadget, gadget::resumed(inside));

                            State::Epsilon
                        }
                        ("Zeta", Some(inside)) => {
                            let mut nest = Nest::default();
                            let state = nest::resumed(&mut nest, inside);

                            self.zeta = sotu::Submachine::resume(nest, state);

                            State::Zeta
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

composition!(blocking, [], blocking_log);

composition!(awaitable, [async], awaitable_log);
