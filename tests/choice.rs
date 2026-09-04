//! Tests of the machines that `#[state_machine]` generates with choices.
//!
//! Each choice function reads data of the machine that the effect of the
//! incoming segment wrote, so that the traces show that the engine calls the
//! function after the effect and before the next segment. The crate denies
//! warnings and missing documentation, because a user crate can deny the same
//! lints for the code that the macro generates.

#![cfg(feature = "macros")]
#![deny(warnings, missing_docs, clippy::all)]

use core::future::Future;
use core::pin::{Pin, pin};
use core::task::{Context as TaskContext, Poll, Waker};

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

// MARK: Fallible choice function

/// The error of the choice function of the gate.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct Jam(u8);

/// The error of the gate, which each `Jam` converts into.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum GateError {
    /// The latch jammed with this code.
    Jammed(u8),
}

impl From<Jam> for GateError {
    fn from(Jam(code): Jam) -> Self {
        Self::Jammed(code)
    }
}

/// A machine whose choice function returns a `Result` with an error that
/// converts into the error of the machine.
mod fallible_machine {
    use super::*;

    pub struct Gate {
        pub stuck: bool,
    }

    #[state_machine(
        initial = State::Closed,
        event = Input,
        context = log: Log,
        error = GateError,
        derive(Eq, PartialEq, Debug),
    )]
    impl Gate {
        #[state]
        fn closed(event: &Input) -> Outcome<Self> {
            match event {
                Input::Start => Transition(Choice::Latch.into()),
                Input::Heat | Input::Chill | Input::Drain => Unhandled,
            }
        }

        #[state]
        fn open() -> Outcome<Self> {
            Unhandled
        }

        #[choice]
        fn latch(&self, log: &mut Log) -> Result<Target<Self>, Jam> {
            log.calls.push("choice latch");

            if self.stuck {
                Err(Jam(3))
            } else {
                Ok(State::Open.into())
            }
        }
    }
}

/// Starts a gate with an empty log.
fn closed_gate(stuck: bool) -> (StateMachine<fallible_machine::Gate>, Log) {
    let mut log = Log::default();
    let Ok(machine) = fallible_machine::Gate { stuck }
        .state_machine()
        .try_init(&mut log)
    else {
        panic!("the initial state of the gate has no function that fails");
    };

    (machine, log)
}

#[test]
fn choice_function_that_returns_ok_gives_its_target_to_the_engine() {
    let (mut machine, mut log) = closed_gate(false);

    let response = machine.handle(Input::Start, &mut log);

    assert!(matches!(response, Ok(Response::Transitioned)));
    assert_eq!(log.calls, ["choice latch"]);
    assert_eq!(machine.state(), Some(&fallible_machine::State::Open));
}

#[test]
fn choice_function_that_fails_converts_its_error_and_poisons_the_machine() {
    let (mut machine, mut log) = closed_gate(true);

    let failure = machine
        .handle(Input::Start, &mut log)
        .expect_err("the choice function fails for a stuck gate");
    let Failure::Execution(failed) = failure else {
        panic!("a failing choice function is an execution failure");
    };

    assert_eq!(
        (failed.error, failed.recovered),
        (GateError::Jammed(3), false)
    );
    assert_eq!(log.calls, ["choice latch"]);
    assert!(machine.is_poisoned());
    assert_eq!(machine.state(), None);
}

// MARK: Awaitable machine

/// A future that returns `Pending` a fixed number of times and then completes.
struct Pause(usize);

impl Future for Pause {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, context: &mut TaskContext<'_>) -> Poll<()> {
        if self.0 == 0 {
            return Poll::Ready(());
        }

        self.0 -= 1;
        context.waker().wake_by_ref();

        Poll::Pending
    }
}

/// Polls `future` until it completes. The result is its output and the number
/// of polls that returned `Pending`, which is the number of suspensions.
fn block_on<F: Future>(future: F) -> (F::Output, usize) {
    let mut future = pin!(future);
    let mut context = TaskContext::from_waker(Waker::noop());
    let mut suspensions = 0;

    loop {
        match future.as_mut().poll(&mut context) {
            Poll::Ready(output) => return (output, suspensions),
            Poll::Pending => suspensions += 1,
        }
    }
}

/// A machine whose choice `Temperature` is an `async fn` that suspends twice,
/// next to the choice `Finish`, which is a plain function.
///
/// ```plain
/// Operating
///   Washing
///   Soaking
///   Rinsing
///   choice Temperature
/// choice Finish
/// ```
mod awaitable_machine {
    use super::*;

    pub struct Washer {
        pub warm: bool,
    }

    #[state_machine(
        initial = CompositeState::Operating,
        event = Input,
        context = log: Log,
        effect = Effect,
        derive(Eq, PartialEq, Debug),
    )]
    impl Washer {
        #[composite_state(
            initial = State::Washing,
            entry = enter_operating,
            exit = leave_operating,
        )]
        fn operating() -> Outcome<Self> {
            Unhandled
        }

        #[state(parent = operating, entry = enter_washing)]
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

        #[state(parent = operating, entry = enter_rinsing)]
        fn rinsing() -> Outcome<Self> {
            Unhandled
        }

        #[choice(parent = operating)]
        async fn temperature(&self, log: &mut Log) -> Target<Self> {
            log.calls.push("choice temperature");
            Pause(2).await;

            if self.warm {
                Target::from(State::Soaking).with(Effect::Soak)
            } else {
                Target::from(State::Rinsing).with(Effect::Rinse)
            }
        }

        #[choice]
        fn finish(log: &mut Log) -> Target<Self> {
            log.calls.push("choice finish");

            CompositeState::Operating.into()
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

        fn enter_soaking(log: &mut Log) {
            log.calls.push("entry soaking");
        }

        fn enter_rinsing(log: &mut Log) {
            log.calls.push("entry rinsing");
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
/// when `warm` is true.
fn washing_awaitable_washer(
    warm: bool,
) -> (
    sotu::awaitable::StateMachine<awaitable_machine::Washer>,
    Log,
) {
    let mut log = Log::default();
    let (machine, suspensions) = block_on(
        awaitable_machine::Washer { warm }
            .state_machine()
            .init(&mut log),
    );

    assert_eq!(suspensions, 0);
    assert_eq!(log.calls, ["entry operating", "entry washing"]);
    assert_eq!(machine.state(), Some(&awaitable_machine::State::Washing));

    log.calls.clear();

    (machine, log)
}

#[test]
fn async_choice_function_picks_the_branch_from_data_that_the_incoming_effect_set() {
    let (mut machine, mut log) = washing_awaitable_washer(false);

    let (response, suspensions) = block_on(machine.handle(Input::Heat, &mut log));

    assert!(matches!(response, Ok(Response::Transitioned)));
    assert_eq!(
        log.calls,
        [
            "event washing",
            "effect warm",
            "choice temperature",
            "effect soak",
            "entry soaking",
        ]
    );
    assert_eq!(suspensions, 2);
    assert_eq!(machine.state(), Some(&awaitable_machine::State::Soaking));
}

#[test]
fn async_choice_function_picks_the_other_branch_when_the_incoming_effect_set_other_data() {
    let (mut machine, mut log) = washing_awaitable_washer(true);

    let (response, suspensions) = block_on(machine.handle(Input::Chill, &mut log));

    assert!(matches!(response, Ok(Response::Transitioned)));
    assert_eq!(
        log.calls,
        [
            "event washing",
            "effect cool",
            "choice temperature",
            "effect rinse",
            "entry rinsing",
        ]
    );
    assert_eq!(suspensions, 2);
    assert_eq!(machine.state(), Some(&awaitable_machine::State::Rinsing));
}

#[test]
fn plain_choice_function_in_the_top_region_of_an_awaitable_machine_leaves_and_reenters_the_composite_state()
 {
    let (mut machine, mut log) = washing_awaitable_washer(true);

    let _ = block_on(machine.handle(Input::Heat, &mut log))
        .0
        .expect("the washer soaks without a failure");
    log.calls.clear();

    let (response, suspensions) = block_on(machine.handle(Input::Drain, &mut log));

    assert!(matches!(response, Ok(Response::Transitioned)));
    assert_eq!(
        log.calls,
        [
            "event soaking",
            "exit operating",
            "choice finish",
            "entry operating",
            "entry washing",
        ]
    );
    assert_eq!(suspensions, 0);
    assert_eq!(machine.state(), Some(&awaitable_machine::State::Washing));
}

// MARK: Fallible awaitable choice function

/// A machine whose `async` choice function suspends once and then returns a
/// `Result` with an error that converts into the error of the machine.
mod awaitable_fallible_machine {
    use super::*;

    pub struct Gate {
        pub stuck: bool,
    }

    #[state_machine(
        initial = State::Closed,
        event = Input,
        context = log: Log,
        error = GateError,
        derive(Eq, PartialEq, Debug),
    )]
    impl Gate {
        #[state]
        fn closed(event: &Input) -> Outcome<Self> {
            match event {
                Input::Start => Transition(Choice::Latch.into()),
                Input::Heat | Input::Chill | Input::Drain => Unhandled,
            }
        }

        #[state]
        fn open() -> Outcome<Self> {
            Unhandled
        }

        #[choice]
        async fn latch(&self, log: &mut Log) -> Result<Target<Self>, Jam> {
            log.calls.push("choice latch");
            Pause(1).await;

            if self.stuck {
                Err(Jam(3))
            } else {
                Ok(State::Open.into())
            }
        }
    }
}

/// Starts an awaitable gate with an empty log.
fn closed_awaitable_gate(
    stuck: bool,
) -> (
    sotu::awaitable::StateMachine<awaitable_fallible_machine::Gate>,
    Log,
) {
    let mut log = Log::default();
    let (started, suspensions) = block_on(
        awaitable_fallible_machine::Gate { stuck }
            .state_machine()
            .try_init(&mut log),
    );
    let Ok(machine) = started else {
        panic!("the initial state of the gate has no function that fails");
    };

    assert_eq!(suspensions, 0);

    (machine, log)
}

#[test]
fn async_choice_function_that_returns_ok_gives_its_target_to_the_engine() {
    let (mut machine, mut log) = closed_awaitable_gate(false);

    let (response, suspensions) = block_on(machine.handle(Input::Start, &mut log));

    assert!(matches!(response, Ok(Response::Transitioned)));
    assert_eq!(log.calls, ["choice latch"]);
    assert_eq!(suspensions, 1);
    assert_eq!(
        machine.state(),
        Some(&awaitable_fallible_machine::State::Open)
    );
}

#[test]
fn async_choice_function_that_fails_converts_its_error_and_poisons_the_machine() {
    let (mut machine, mut log) = closed_awaitable_gate(true);

    let (response, suspensions) = block_on(machine.handle(Input::Start, &mut log));
    let failure = response.expect_err("the choice function fails for a stuck gate");
    let Failure::Execution(failed) = failure else {
        panic!("a failing choice function is an execution failure");
    };

    assert_eq!(
        (failed.error, failed.recovered),
        (GateError::Jammed(3), false)
    );
    assert_eq!(log.calls, ["choice latch"]);
    assert_eq!(suspensions, 1);
    assert!(machine.is_poisoned());
    assert_eq!(machine.state(), None);
}
