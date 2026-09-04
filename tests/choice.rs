//! Tests of the machines that `#[state_machine]` generates with choices.
//!
//! Each choice function reads data of the machine that the effect of the
//! incoming segment wrote, so that the traces show that the engine calls the
//! function after the effect and before the next segment. The crate denies
//! warnings and missing documentation, because a user crate can deny the same
//! lints for the code that the macro generates.

#![cfg(feature = "macros")]
#![deny(warnings, missing_docs, clippy::all)]

use sotu::blocking::StateMachine;
use sotu::prelude::*;

/// The calls of the functions of a machine, in order.
#[derive(Default)]
pub struct Log {
    calls: Vec<&'static str>,
}

/// The events of the machines.
#[derive(Debug)]
pub enum Input {
    /// Answered by `Idle`: a transition to the composite state `Operating`.
    Start,
    /// Answered by `Washing`: a transition to the choice `Temperature`, with
    /// the effect `Warm`.
    Heat,
    /// Answered by `Washing`: a transition to the choice `Temperature`, with
    /// the effect `Cool`.
    Chill,
    /// Answered by `Soaking` and `Rinsing`: a transition to the choice
    /// `Finish`, which lies outside of `Operating`.
    Drain,
}

/// The effects of the transitions. Each one sets the data of the machine that a
/// choice function reads, or only leaves a call in the log.
#[derive(Debug)]
pub enum Effect {
    /// Sets `warm`.
    Warm,
    /// Clears `warm`.
    Cool,
    /// Leaves a call in the log.
    Soak,
    /// Leaves a call in the log.
    Rinse,
}

// MARK: Blocking machine

/// A machine with two choices.
///
/// ```plain
/// Idle
/// Operating
///   Washing
///   Soaking
///   Rinsing
///   choice Temperature
/// choice Finish
/// ```
mod blocking_machine {
    use super::*;

    pub struct Washer {
        pub warm: bool,
    }

    #[state_machine(
        initial = State::Idle,
        event = Input,
        context = log: Log,
        effect = Effect,
        derive(Eq, PartialEq, Debug),
    )]
    impl Washer {
        #[state(entry = enter_idle)]
        fn idle(event: &Input, log: &mut Log) -> Outcome<Self> {
            log.calls.push("event idle");

            match event {
                Input::Start => Transition(CompositeState::Operating.into()),
                Input::Heat | Input::Chill | Input::Drain => Unhandled,
            }
        }

        #[composite_state(
            initial = State::Washing,
            entry = enter_operating,
            exit = leave_operating,
        )]
        fn operating(log: &mut Log) -> Outcome<Self> {
            log.calls.push("event operating");

            Unhandled
        }

        #[state(parent = operating, entry = enter_washing, exit = leave_washing)]
        fn washing(event: &Input, log: &mut Log) -> Outcome<Self> {
            log.calls.push("event washing");

            match event {
                Input::Heat => Transition(Choice::Temperature.into()).with(Effect::Warm),
                Input::Chill => Transition(Choice::Temperature.into()).with(Effect::Cool),
                Input::Start | Input::Drain => Unhandled,
            }
        }

        #[state(parent = operating, entry = enter_soaking)]
        fn soaking(event: &Input, log: &mut Log) -> Outcome<Self> {
            log.calls.push("event soaking");

            match event {
                Input::Drain => Transition(Choice::Finish.into()),
                Input::Start | Input::Heat | Input::Chill => Unhandled,
            }
        }

        #[state(parent = operating, entry = enter_rinsing, exit = leave_rinsing)]
        fn rinsing(event: &Input, log: &mut Log) -> Outcome<Self> {
            log.calls.push("event rinsing");

            match event {
                Input::Drain => Transition(Choice::Finish.into()),
                Input::Start | Input::Heat | Input::Chill => Unhandled,
            }
        }

        #[choice(parent = operating)]
        fn temperature(&self, log: &mut Log) -> Target<Self> {
            log.calls.push("choice temperature");

            if self.warm {
                Target::from(State::Soaking).with(Effect::Soak)
            } else {
                Target::from(State::Rinsing).with(Effect::Rinse)
            }
        }

        #[choice]
        fn finish(log: &mut Log) -> Target<Self> {
            log.calls.push("choice finish");

            State::Idle.into()
        }

        fn enter_idle(log: &mut Log) {
            log.calls.push("entry idle");
        }

        fn enter_operating(log: &mut Log) {
            log.calls.push("entry operating");
        }

        fn leave_operating(log: &mut Log) {
            log.calls.push("exit operating");
        }

        fn enter_washing(log: &mut Log) {
            log.calls.push("entry washing");
        }

        fn leave_washing(log: &mut Log) {
            log.calls.push("exit washing");
        }

        fn enter_soaking(log: &mut Log) {
            log.calls.push("entry soaking");
        }

        fn enter_rinsing(log: &mut Log) {
            log.calls.push("entry rinsing");
        }

        fn leave_rinsing(log: &mut Log) {
            log.calls.push("exit rinsing");
        }

        #[effect]
        fn apply(&mut self, effect: Effect, log: &mut Log) {
            match effect {
                Effect::Warm => {
                    self.warm = true;
                    log.calls.push("effect warm");
                }
                Effect::Cool => {
                    self.warm = false;
                    log.calls.push("effect cool");
                }
                Effect::Soak => log.calls.push("effect soak"),
                Effect::Rinse => log.calls.push("effect rinse"),
            }
        }
    }
}

/// Starts a washer in `Washing` with an empty log. The machine starts warm
/// when `warm` is true, so that the choice would pick `Soaking` without an
/// effect that clears the flag.
fn washing_washer(warm: bool) -> (StateMachine<blocking_machine::Washer>, Log) {
    let mut log = Log::default();
    let mut machine = blocking_machine::Washer { warm }
        .state_machine()
        .init(&mut log);

    let _ = machine
        .handle(Input::Start, &mut log)
        .expect("the washer starts without a failure");

    assert_eq!(machine.state(), Some(&blocking_machine::State::Washing));

    log.calls.clear();

    (machine, log)
}

#[test]
fn choice_function_picks_the_branch_from_data_that_the_incoming_effect_set() {
    let (mut machine, mut log) = washing_washer(false);

    let response = machine.handle(Input::Heat, &mut log);

    assert!(matches!(response, Ok(Response::Transitioned)));
    assert_eq!(
        log.calls,
        [
            "event washing",
            "exit washing",
            "effect warm",
            "choice temperature",
            "effect soak",
            "entry soaking",
        ]
    );
    assert_eq!(machine.state(), Some(&blocking_machine::State::Soaking));
}

#[test]
fn choice_function_picks_the_other_branch_when_the_incoming_effect_set_other_data() {
    let (mut machine, mut log) = washing_washer(true);

    let response = machine.handle(Input::Chill, &mut log);

    assert!(matches!(response, Ok(Response::Transitioned)));
    assert_eq!(
        log.calls,
        [
            "event washing",
            "exit washing",
            "effect cool",
            "choice temperature",
            "effect rinse",
            "entry rinsing",
        ]
    );
    assert_eq!(machine.state(), Some(&blocking_machine::State::Rinsing));
}

#[test]
fn choice_in_the_top_region_exits_the_composite_state_before_its_function_runs() {
    let (mut machine, mut log) = washing_washer(false);

    let _ = machine
        .handle(Input::Chill, &mut log)
        .expect("the washer rinses without a failure");
    log.calls.clear();

    let response = machine.handle(Input::Drain, &mut log);

    assert!(matches!(response, Ok(Response::Transitioned)));
    assert_eq!(
        log.calls,
        [
            "event rinsing",
            "exit rinsing",
            "exit operating",
            "choice finish",
            "entry idle",
        ]
    );
    assert_eq!(machine.state(), Some(&blocking_machine::State::Idle));
}

#[test]
fn choice_variants_convert_into_targets_and_name_the_composite_state_that_contains_them() {
    use blocking_machine::{Choice, CompositeState, Washer};

    assert_eq!(
        [
            <Washer as Machine>::choice_parent(&Choice::Temperature),
            <Washer as Machine>::choice_parent(&Choice::Finish),
        ],
        [Some(CompositeState::Operating), None]
    );
    assert_eq!(
        format!("{:?}", Target::<Washer>::from(Choice::Finish)),
        "Target { vertex: Choice(Finish), effect: None }"
    );
}
