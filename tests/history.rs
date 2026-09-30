//! Tests of the machines that `#[state_machine]` generates with history.
//!
//! The machines have the hierarchy below. `Outer` records shallow history and
//! `Inner` records deep history, so that one machine restores both kinds. The
//! states `Beside` and `Shallow` carry a counter, which shows that a restored
//! state has the data that it had when the machine left it.
//!
//! ```plain
//! Idle
//! Outer (shallow history)
//!   Inner (deep history)
//!     Deep
//!     Beside (counter)
//!     Over (final)
//!   Shallow (counter)
//! ```
//!
//! The crate denies warnings, missing documentation and the default lints of
//! clippy, because a user crate can deny the same lints.

#![cfg(feature = "macros")]
#![deny(warnings, missing_docs, clippy::all)]

use core::future::Future;
use core::pin::pin;
use core::task::{Context as TaskContext, Poll, Waker};

use sotu::blocking::StateMachine;
use sotu::prelude::*;

/// The calls of the behaviors, in order, with the counter of a state where it
/// has one.
type Trace = Vec<String>;

/// The events of the machines.
#[derive(Debug)]
pub enum Input {
    /// Answered by `Idle`: a transition to `Beside`.
    ToBeside,
    /// Answered by `Idle`: a transition to `Shallow`.
    ToShallow,
    /// Answered by `Idle`: a transition to the final state `Over`.
    ToOver,
    /// Answered by `Idle`: a transition to the history of `Outer`.
    ResumeOuter,
    /// Answered by `Idle`: a transition to the history of `Inner`.
    ResumeInner,
    /// Answered by `Beside` and `Shallow`: counts one.
    Count,
    /// Answered by `Outer`: a transition to `Idle`.
    Leave,
}

/// The effects of the transitions.
pub enum Effect {
    /// The transition of `Idle` to a history target.
    Resumed,
    /// The initial transition of `Outer`.
    OuterInitial,
    /// The initial transition of `Inner`.
    InnerInitial,
    /// The default history target.
    Chosen,
}

/// Defines the machine `Washer` in the module `$module`.
///
/// The tokens of `outer` and `inner` are the value of the key `history` of the
/// composite state, and the tokens of `enter_beside` are the entry behavior of
/// `Beside`, which is a plain `fn` or an `async fn`.
macro_rules! washer {
    (
        $module:ident,
        outer = [$($outer:tt)*],
        inner = [$($inner:tt)*],
        enter_beside = [$($enter_beside:tt)*]
    ) => {
        mod $module {
            use super::*;

            pub struct Washer;

            #[state_machine(
                initial = State::Idle,
                event = Input,
                context = trace: Trace,
                effect = Effect,
                derive(Debug),
            )]
            impl Washer {
                #[state(entry = enter_idle, exit = leave_idle)]
                fn idle(event: &Input) -> Outcome<Self> {
                    match event {
                        Input::ToBeside => Transition(State::Beside { visits: 0 }.into()),
                        Input::ToShallow => Transition(State::Shallow { count: 0 }.into()),
                        Input::ToOver => Transition(State::Over.into()),
                        Input::ResumeOuter => Transition(
                            Target::history(CompositeState::Outer).with(Effect::Resumed),
                        ),
                        Input::ResumeInner => Transition(
                            Target::history(CompositeState::Inner).with(Effect::Resumed),
                        ),
                        Input::Count | Input::Leave => Unhandled,
                    }
                }

                #[composite_state(
                    initial = Target::from(CompositeState::Inner).with(Effect::OuterInitial),
                    entry = enter_outer,
                    exit = leave_outer,
                    history = $($outer)*,
                )]
                fn outer(event: &Input) -> Outcome<Self> {
                    match event {
                        Input::Leave => Transition(State::Idle.into()),
                        _ => Unhandled,
                    }
                }

                #[composite_state(
                    parent = outer,
                    initial = Target::from(State::Deep).with(Effect::InnerInitial),
                    entry = enter_inner,
                    exit = leave_inner,
                    history = $($inner)*,
                )]
                fn inner(event: &Input) -> Outcome<Self> {
                    let _ = event;

                    Unhandled
                }

                #[state(parent = inner, entry = enter_deep, exit = leave_deep)]
                fn deep(event: &Input) -> Outcome<Self> {
                    let _ = event;

                    Unhandled
                }

                #[state(parent = inner, entry = enter_beside, exit = leave_beside)]
                fn beside(event: &Input, visits: &mut u32) -> Outcome<Self> {
                    match event {
                        Input::Count => {
                            *visits += 1;

                            Handled
                        }
                        _ => Unhandled,
                    }
                }

                #[final_state(parent = inner)]
                fn over() {}

                #[state(parent = outer, entry = enter_shallow, exit = leave_shallow)]
                fn shallow(event: &Input, count: &mut u32) -> Outcome<Self> {
                    match event {
                        Input::Count => {
                            *count += 1;

                            Handled
                        }
                        _ => Unhandled,
                    }
                }

                fn enter_idle(trace: &mut Trace) {
                    trace.push("entry idle".to_owned());
                }

                fn leave_idle(trace: &mut Trace) {
                    trace.push("exit idle".to_owned());
                }

                fn enter_outer(trace: &mut Trace) {
                    trace.push("entry outer".to_owned());
                }

                fn leave_outer(trace: &mut Trace) {
                    trace.push("exit outer".to_owned());
                }

                fn enter_inner(trace: &mut Trace) {
                    trace.push("entry inner".to_owned());
                }

                fn leave_inner(trace: &mut Trace) {
                    trace.push("exit inner".to_owned());
                }

                fn enter_deep(trace: &mut Trace) {
                    trace.push("entry deep".to_owned());
                }

                fn leave_deep(trace: &mut Trace) {
                    trace.push("exit deep".to_owned());
                }

                $($enter_beside)*

                fn leave_beside(visits: &mut u32, trace: &mut Trace) {
                    trace.push(format!("exit beside {visits}"));
                }

                fn enter_shallow(count: &mut u32, trace: &mut Trace) {
                    trace.push(format!("entry shallow {count}"));
                }

                fn leave_shallow(count: &mut u32, trace: &mut Trace) {
                    trace.push(format!("exit shallow {count}"));
                }

                #[effect]
                fn apply(effect: Effect, trace: &mut Trace) {
                    trace.push(
                        match effect {
                            Effect::Resumed => "effect resumed",
                            Effect::OuterInitial => "effect outer initial",
                            Effect::InnerInitial => "effect inner initial",
                            Effect::Chosen => "effect chosen",
                        }
                        .to_owned(),
                    );
                }
            }
        }
    };
}

washer!(
    plain,
    outer = [shallow],
    inner = [deep],
    enter_beside = [
        fn enter_beside(visits: &mut u32, trace: &mut Trace) {
            trace.push(format!("entry beside {visits}"));
        }
    ]
);

// The kinds of `plain` the other way round, so that deep history reaches over
// two levels.
washer!(
    reversed,
    outer = [deep],
    inner = [shallow],
    enter_beside = [
        fn enter_beside(visits: &mut u32, trace: &mut Trace) {
            trace.push(format!("entry beside {visits}"));
        }
    ]
);

// The default history targets carry a counter that no test counts up to, so
// that a restored state shows whether the machine took the default target.
washer!(
    defaults,
    outer = [shallow(Target::from(State::Shallow { count: 7 }).with(Effect::Chosen))],
    inner = [deep(State::Beside { visits: 5 })],
    enter_beside = [
        fn enter_beside(visits: &mut u32, trace: &mut Trace) {
            trace.push(format!("entry beside {visits}"));
        }
    ]
);

washer!(
    suspending,
    outer = [shallow],
    inner = [deep],
    enter_beside = [
        async fn enter_beside(visits: &mut u32, trace: &mut Trace) {
            Pause(1).await;
            trace.push(format!("entry beside {visits}"));
        }
    ]
);

// MARK: Support

/// A future that returns `Pending` once and then completes.
struct Pause(usize);

impl Future for Pause {
    type Output = ();

    fn poll(mut self: core::pin::Pin<&mut Self>, context: &mut TaskContext<'_>) -> Poll<()> {
        if self.0 == 0 {
            return Poll::Ready(());
        }

        self.0 -= 1;
        context.waker().wake_by_ref();

        Poll::Pending
    }
}

/// Polls `future` until it completes.
fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = TaskContext::from_waker(Waker::noop());

    loop {
        if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
            return output;
        }
    }
}

/// Initializes the blocking machine of the module `$module` and returns it with
/// an empty trace, so that the trace of a test starts with its first event.
macro_rules! started {
    ($module:ident) => {{
        let mut trace = Trace::new();
        let machine: StateMachine<_> = $module::Washer.state_machine().init(&mut trace);

        trace.clear();

        (machine, trace)
    }};
}

/// Initializes the awaitable machine of the module `$module` and returns it
/// with an empty trace.
macro_rules! started_awaitable {
    ($module:ident) => {{
        let mut trace = Trace::new();
        let machine = block_on($module::Washer.state_machine().init(&mut trace));

        trace.clear();

        (machine, trace)
    }};
}

/// Sends `$input` to the blocking machine and asserts the kind of response.
macro_rules! send {
    ($machine:ident, $trace:ident, $input:expr, $response:ident) => {{
        let response = $machine.handle($input, &mut $trace);

        assert!(matches!(response, Ok(Response::$response)), "{response:?}");
    }};
}

/// Sends `$input` to the awaitable machine and asserts the kind of response.
macro_rules! send_awaitable {
    ($machine:ident, $trace:ident, $input:expr, $response:ident) => {{
        let response = block_on($machine.handle($input, &mut $trace));

        assert!(matches!(response, Ok(Response::$response)), "{response:?}");
    }};
}

/// Returns the state of `$machine` as the text of its `Debug` impl.
macro_rules! state_of {
    ($machine:ident) => {
        format!("{:?}", $machine.state())
    };
}

// MARK: Shallow history

#[test]
fn shallow_history_enters_a_composite_substate_by_default_and_not_the_recorded_leaf() {
    let (mut machine, mut trace) = started!(plain);

    send!(machine, trace, Input::ToBeside, Transitioned);
    send!(machine, trace, Input::Leave, Transitioned);
    trace.clear();
    send!(machine, trace, Input::ResumeOuter, Transitioned);

    assert_eq!(
        trace,
        [
            "exit idle",
            "effect resumed",
            "entry outer",
            "entry inner",
            "effect inner initial",
            "entry deep",
        ]
    );
    assert_eq!(state_of!(machine), "Some(Deep)");
}

#[test]
fn shallow_history_restores_a_leaf_in_the_composite_state_with_its_counter() {
    let (mut machine, mut trace) = started!(plain);

    send!(machine, trace, Input::ToShallow, Transitioned);
    send!(machine, trace, Input::Count, Consumed);
    send!(machine, trace, Input::Count, Consumed);
    trace.clear();
    send!(machine, trace, Input::Leave, Transitioned);

    assert_eq!(trace, ["exit shallow 2", "exit outer", "entry idle"]);

    trace.clear();
    send!(machine, trace, Input::ResumeOuter, Transitioned);

    assert_eq!(
        trace,
        [
            "exit idle",
            "effect resumed",
            "entry outer",
            "entry shallow 2",
        ]
    );
    assert_eq!(state_of!(machine), "Some(Shallow { count: 2 })");
}

// MARK: Deep history

#[test]
fn deep_history_restores_the_leaf_below_two_levels_with_its_counter_and_no_initial_effect() {
    let (mut machine, mut trace) = started!(plain);

    send!(machine, trace, Input::ToBeside, Transitioned);

    for _ in 0..3 {
        send!(machine, trace, Input::Count, Consumed);
    }

    trace.clear();
    send!(machine, trace, Input::Leave, Transitioned);

    assert_eq!(
        trace,
        ["exit beside 3", "exit inner", "exit outer", "entry idle"]
    );

    trace.clear();
    send!(machine, trace, Input::ResumeInner, Transitioned);

    assert_eq!(
        trace,
        [
            "exit idle",
            "effect resumed",
            "entry outer",
            "entry inner",
            "entry beside 3",
        ]
    );
    assert_eq!(state_of!(machine), "Some(Beside { visits: 3 })");
}

#[test]
fn deep_history_enters_the_composite_state_by_default_after_it_was_left_from_a_final_state() {
    let (mut machine, mut trace) = started!(plain);

    send!(machine, trace, Input::ToOver, Transitioned);
    trace.clear();
    send!(machine, trace, Input::Leave, Transitioned);

    assert_eq!(trace, ["exit inner", "exit outer", "entry idle"]);

    trace.clear();
    send!(machine, trace, Input::ResumeInner, Transitioned);

    assert_eq!(
        trace,
        [
            "exit idle",
            "effect resumed",
            "entry outer",
            "entry inner",
            "effect inner initial",
            "entry deep",
        ]
    );
    assert_eq!(state_of!(machine), "Some(Deep)");
}

#[test]
fn deep_history_of_the_outer_composite_state_restores_the_leaf_two_levels_below() {
    let (mut machine, mut trace) = started!(reversed);

    send!(machine, trace, Input::ToBeside, Transitioned);
    send!(machine, trace, Input::Count, Consumed);
    send!(machine, trace, Input::Count, Consumed);
    send!(machine, trace, Input::Leave, Transitioned);
    trace.clear();
    send!(machine, trace, Input::ResumeOuter, Transitioned);

    assert_eq!(
        trace,
        [
            "exit idle",
            "effect resumed",
            "entry outer",
            "entry inner",
            "entry beside 2",
        ]
    );
    assert_eq!(state_of!(machine), "Some(Beside { visits: 2 })");
}

// uml[verify sm.pseudo.history-kinds]
#[test]
fn one_machine_restores_shallow_history_of_one_composite_state_and_deep_history_of_another() {
    let (mut machine, mut trace) = started!(plain);

    send!(machine, trace, Input::ToBeside, Transitioned);
    send!(machine, trace, Input::Count, Consumed);
    send!(machine, trace, Input::Leave, Transitioned);
    trace.clear();
    send!(machine, trace, Input::ResumeInner, Transitioned);

    // The deep history of `Inner` restores the leaf.
    assert_eq!(
        trace,
        [
            "exit idle",
            "effect resumed",
            "entry outer",
            "entry inner",
            "entry beside 1",
        ]
    );

    send!(machine, trace, Input::Leave, Transitioned);
    trace.clear();
    send!(machine, trace, Input::ResumeOuter, Transitioned);

    // The shallow history of `Outer` restores `Inner` only, which starts with
    // its initial transition.
    assert_eq!(
        trace,
        [
            "exit idle",
            "effect resumed",
            "entry outer",
            "entry inner",
            "effect inner initial",
            "entry deep",
        ]
    );
    assert_eq!(state_of!(machine), "Some(Deep)");
}

// MARK: Composite states that never exited

#[test]
fn history_target_of_a_composite_state_that_never_exited_runs_its_initial_transition() {
    let (mut machine, mut trace) = started!(plain);

    send!(machine, trace, Input::ResumeOuter, Transitioned);

    assert_eq!(
        trace,
        [
            "exit idle",
            "effect resumed",
            "entry outer",
            "effect outer initial",
            "entry inner",
            "effect inner initial",
            "entry deep",
        ]
    );

    let (mut machine, mut trace) = started!(plain);

    send!(machine, trace, Input::ResumeInner, Transitioned);

    assert_eq!(
        trace,
        [
            "exit idle",
            "effect resumed",
            "entry outer",
            "entry inner",
            "effect inner initial",
            "entry deep",
        ]
    );
}

#[test]
fn reset_empties_the_history_of_every_composite_state() {
    let (mut machine, mut trace) = started!(plain);

    send!(machine, trace, Input::ToBeside, Transitioned);
    send!(machine, trace, Input::Count, Consumed);
    send!(machine, trace, Input::Leave, Transitioned);
    machine.reset(&mut trace);
    trace.clear();
    send!(machine, trace, Input::ResumeInner, Transitioned);

    assert_eq!(
        trace,
        [
            "exit idle",
            "effect resumed",
            "entry outer",
            "entry inner",
            "effect inner initial",
            "entry deep",
        ]
    );
}

// MARK: Default history targets

// uml[verify sm.pseudo.default-history-transition]
// uml[verify sm.pseudo.default-shallow-history]
#[test]
fn shallow_history_target_of_a_composite_state_that_never_exited_enters_its_default_target() {
    let (mut machine, mut trace) = started!(defaults);

    send!(machine, trace, Input::ResumeOuter, Transitioned);

    assert_eq!(
        trace,
        [
            "exit idle",
            "effect resumed",
            "entry outer",
            "effect chosen",
            "entry shallow 7",
        ]
    );
    assert_eq!(state_of!(machine), "Some(Shallow { count: 7 })");
}

// uml[verify sm.pseudo.default-history-transition]
#[test]
fn deep_history_target_of_a_composite_state_that_never_exited_enters_its_default_target() {
    let (mut machine, mut trace) = started!(defaults);

    send!(machine, trace, Input::ResumeInner, Transitioned);

    assert_eq!(
        trace,
        [
            "exit idle",
            "effect resumed",
            "entry outer",
            "entry inner",
            "entry beside 5",
        ]
    );
    assert_eq!(state_of!(machine), "Some(Beside { visits: 5 })");
}

#[test]
fn default_history_target_applies_after_the_composite_state_was_left_from_a_final_state() {
    let (mut machine, mut trace) = started!(defaults);

    send!(machine, trace, Input::ToOver, Transitioned);
    send!(machine, trace, Input::Leave, Transitioned);
    trace.clear();
    send!(machine, trace, Input::ResumeInner, Transitioned);

    assert_eq!(
        trace,
        [
            "exit idle",
            "effect resumed",
            "entry outer",
            "entry inner",
            "entry beside 5",
        ]
    );
}

#[test]
fn default_history_target_is_ignored_while_the_composite_state_has_a_recorded_leaf() {
    let (mut machine, mut trace) = started!(defaults);

    send!(machine, trace, Input::ToShallow, Transitioned);
    send!(machine, trace, Input::Leave, Transitioned);
    trace.clear();
    send!(machine, trace, Input::ResumeOuter, Transitioned);

    assert_eq!(
        trace,
        [
            "exit idle",
            "effect resumed",
            "entry outer",
            "entry shallow 0",
        ]
    );
}

// MARK: Awaitable machine

#[test]
fn awaitable_machine_restores_shallow_and_deep_history_with_the_counter() {
    let (mut machine, mut trace) = started_awaitable!(suspending);

    send_awaitable!(machine, trace, Input::ToBeside, Transitioned);
    send_awaitable!(machine, trace, Input::Count, Consumed);
    send_awaitable!(machine, trace, Input::Count, Consumed);
    send_awaitable!(machine, trace, Input::Leave, Transitioned);
    trace.clear();
    send_awaitable!(machine, trace, Input::ResumeInner, Transitioned);

    assert_eq!(
        trace,
        [
            "exit idle",
            "effect resumed",
            "entry outer",
            "entry inner",
            "entry beside 2",
        ]
    );

    send_awaitable!(machine, trace, Input::Leave, Transitioned);
    trace.clear();
    send_awaitable!(machine, trace, Input::ResumeOuter, Transitioned);

    assert_eq!(
        trace,
        [
            "exit idle",
            "effect resumed",
            "entry outer",
            "entry inner",
            "effect inner initial",
            "entry deep",
        ]
    );
    assert_eq!(state_of!(machine), "Some(Deep)");
}

// MARK: Machines without history

/// A token without `Clone`, `Copy`, `Debug` or `Default`.
pub struct Token(u8);

/// A machine without history whose state data is not `Clone`.
mod without_history {
    use super::*;

    pub struct Plain;

    #[state_machine(initial = State::Idle, event = Input)]
    impl Plain {
        #[state]
        fn idle(event: &Input) -> Outcome<Self> {
            match event {
                Input::ToBeside => Transition(State::Holding { token: Token(3) }.into()),
                _ => Unhandled,
            }
        }

        #[composite_state(initial = State::Holding { token: Token(1) })]
        fn outer(event: &Input) -> Outcome<Self> {
            match event {
                Input::Leave => Transition(State::Idle.into()),
                _ => Unhandled,
            }
        }

        #[state(parent = outer)]
        fn holding(event: &Input, token: &mut Token) -> Outcome<Self> {
            match event {
                Input::Count => {
                    token.0 += 1;

                    Handled
                }
                _ => Unhandled,
            }
        }
    }
}

/// Requires `M` to declare no history storage.
fn requires_no_history<M: sotu::Machine<History = ()>>() {}

#[test]
fn machine_without_history_needs_no_clone_for_its_data_and_has_no_storage() {
    requires_no_history::<without_history::Plain>();

    let mut context = ();
    let mut machine = without_history::Plain.state_machine().init(&mut context);

    assert!(matches!(
        machine.handle(Input::ToBeside, &mut context),
        Ok(Response::Transitioned)
    ));
    assert!(matches!(
        machine.handle(Input::Count, &mut context),
        Ok(Response::Consumed)
    ));
    assert!(matches!(
        machine.state(),
        Some(without_history::State::Holding { token: Token(4) })
    ));
    assert!(matches!(
        machine.handle(Input::Leave, &mut context),
        Ok(Response::Transitioned)
    ));
    assert!(matches!(
        machine.state(),
        Some(without_history::State::Idle)
    ));
}
