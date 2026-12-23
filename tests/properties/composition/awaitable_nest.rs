//! The child machine `Nest` of the `composition` fixture, generated for the
//! awaitable engine.
//!
//! The machine has the states, the transitions and the exit points of the
//! machine in "nest.rs". Every function except the entry point function is an
//! `async fn`.

use sotu::prelude::*;

use super::awaitable_mini::{self, Mini};
use super::description::nest as description;
use super::{
    Effect, MiniEntry, MiniExit, N_BACK, N_NOTE, N_QUIT, N_STEP, NestEntry, NestExit, NestInput,
};
use crate::harness::{Fault, GUARD_B, Log};
use crate::model::{Call, Configuration};
use crate::subject::{child_leaf, configuration_of};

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
    async fn lobby(input: &NestInput, log: &mut Log) -> Result<Outcome<Self>, Fault> {
        log.simple_paused(Call::event("Lobby")).await?;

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
    async fn bay(input: &NestInput, log: &mut Log) -> Result<Outcome<Self>, Fault> {
        log.simple_paused(Call::event("Bay")).await?;

        Ok(match input.0.kind {
            N_BACK => Transition(Target::from(State::Lobby).with(Effect::Taken)),
            _ => Unhandled,
        })
    }

    async fn enter_lobby(log: &mut Log) -> Result<(), Fault> {
        log.simple_paused(Call::entry("Lobby")).await
    }

    async fn leave_lobby(log: &mut Log) -> Result<(), Fault> {
        log.simple_paused(Call::exit("Lobby")).await
    }

    async fn enter_bay(log: &mut Log) -> Result<(), Fault> {
        log.simple_paused(Call::entry("Bay")).await
    }

    async fn leave_bay(log: &mut Log) -> Result<(), Fault> {
        log.simple_paused(Call::exit("Bay")).await
    }

    async fn complete_bay(log: &mut Log) -> Result<Outcome<Self>, Fault> {
        log.simple_paused(Call::completion("Bay")).await?;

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
    async fn apply(effect: Effect, log: &mut Log) -> Result<(), Fault> {
        log.simple_paused(Call::effect(effect.name())).await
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
            inside: Some(Box::new(awaitable_mini::configuration(child_leaf(
                &machine.bay,
            )))),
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
            machine.bay = sotu::Submachine::resume(Mini, awaitable_mini::resumed(inside));

            State::Bay
        }
        (name, _) => panic!("the child has no state `{name}` with this configuration"),
    }
}
