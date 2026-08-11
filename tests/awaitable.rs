//! Tests of the mode that `#[state_machine]` chooses from the functions of the
//! `impl` block.
//!
//! The futures run on a loop that polls them with a waker that does nothing. The
//! loop counts the polls that return `Pending`, which is the number of
//! suspensions of the step. The crate denies warnings and missing
//! documentation, because a user crate can deny the same lints for the code
//! that the macro generates.

#![cfg(feature = "macros")]
#![deny(warnings, missing_docs, clippy::all)]

use core::future::Future;
use core::pin::{Pin, pin};
use core::task::{Context as TaskContext, Poll, Waker};

use sotu::prelude::*;

// MARK: Support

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
/// of polls that returned `Pending`.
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

/// The events of the machines.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Signal {
    /// Moves a machine from rest to work.
    Press,
    /// Sends a machine to rest or to a failing state.
    Hold,
    /// Moves a machine back one step.
    Release,
}

/// The context of the machines: a buffer that the caller owns. Each function
/// appends a line to it, so that the buffer shows the order of the calls.
pub struct Log<'ctx, 'data: 'ctx> {
    lines: &'ctx mut Vec<&'data str>,
}

/// The effect of a transition.
pub struct Surge;

/// What a test sees of one signal: the response, the active state afterwards,
/// the lines that the functions wrote and the number of suspensions.
type Observed = (&'static str, String, Vec<&'static str>, usize);

/// Returns the name of the response, or of the failure.
fn describe<M: Machine>(result: &Result<Response<M>, Failure<M>>) -> &'static str {
    match result {
        Ok(Response::Consumed) => "Consumed",
        Ok(Response::Transitioned) => "Transitioned",
        Ok(Response::Discarded) => "Discarded",
        Ok(Response::Deferred(_)) => "Deferred",
        Ok(Response::Terminated) => "Terminated",
        Err(Failure::Execution(failed)) if failed.recovered => "Recovered",
        Err(_) => "Failed",
    }
}

// MARK: Lamp

/// Defines the lamp in the module `$module`. The tokens after the name are the
/// function `flash`, which is the entry behavior of `bright`. The other
/// functions of the lamp are the same in each mode.
macro_rules! lamp {
    ($module:ident, $($flash:tt)*) => {
        mod $module {
            use super::*;

            pub struct Lamp;

            #[state_machine(
                initial = State::Off,
                event = signal: Signal,
                context = log: Log<'ctx, 'data>,
                effect = Surge,
                derive(Debug),
            )]
            impl Lamp {
                #[state]
                fn off(log: &mut Log<'_, '_>, signal: &Signal) -> Outcome<Self> {
                    log.lines.push("off handler");

                    match signal {
                        Signal::Press => Transition(State::Dim.into()),
                        Signal::Hold | Signal::Release => Unhandled,
                    }
                }

                #[composite_state(initial = State::Dim, entry = power_up, exit = power_down)]
                fn powered(log: &mut Log<'_, '_>, signal: &Signal) -> Outcome<Self> {
                    log.lines.push("powered handler");

                    match signal {
                        Signal::Hold => Transition(State::Off.into()),
                        Signal::Press | Signal::Release => Unhandled,
                    }
                }

                #[state(parent = powered)]
                fn dim(log: &mut Log<'_, '_>, signal: &Signal) -> Outcome<Self> {
                    log.lines.push("dim handler");

                    match signal {
                        Signal::Press => Transition(State::Bright.into()).with(Surge),
                        Signal::Hold | Signal::Release => Unhandled,
                    }
                }

                #[state(parent = powered, entry = flash, exit = fade, completion = settle)]
                fn bright(log: &mut Log<'_, '_>, signal: &Signal) -> Outcome<Self> {
                    log.lines.push("bright handler");

                    match signal {
                        Signal::Release => Transition(State::Dim.into()),
                        Signal::Press | Signal::Hold => Unhandled,
                    }
                }

                fn power_up(log: &mut Log<'_, '_>) {
                    log.lines.push("powered entry");
                }

                fn power_down(log: &mut Log<'_, '_>) {
                    log.lines.push("powered exit");
                }

                $($flash)*

                fn fade(log: &mut Log<'_, '_>) {
                    log.lines.push("bright exit");
                }

                fn settle(log: &mut Log<'_, '_>) -> Outcome<Self> {
                    log.lines.push("bright completion");

                    Unhandled
                }

                #[effect]
                fn pulse(log: &mut Log<'_, '_>, surge: Surge) {
                    let Surge = surge;

                    log.lines.push("effect surge");
                }
            }
        }
    };
}

// The lamp with plain functions only.
lamp!(
    blocking_lamp,
    fn flash(log: &mut Log<'_, '_>) {
        log.lines.push("bright entry");
    }
);

// The lamp whose entry behavior of `bright` suspends twice. The function is the
// only `async fn` of the block.
lamp!(
    suspending_lamp,
    async fn flash(log: &mut Log<'_, '_>) {
        log.lines.push("bright entry");
        Pause(2).await;
    }
);

/// The signals that the tests send to each lamp.
const LAMP_SIGNALS: [Signal; 6] = [
    Signal::Press,
    Signal::Press,
    Signal::Release,
    Signal::Press,
    Signal::Hold,
    Signal::Release,
];

/// What a lamp does for `LAMP_SIGNALS`: the response, the state afterwards and
/// the lines of each signal. The numbers of suspensions are the ones of the
/// lamp whose `flash` suspends twice. The blocking lamp has none.
fn expected_lamp_run() -> Vec<Observed> {
    vec![
        (
            "Transitioned",
            "Some(Dim)".to_owned(),
            vec!["off handler", "powered entry"],
            0,
        ),
        (
            "Transitioned",
            "Some(Bright)".to_owned(),
            vec![
                "dim handler",
                "effect surge",
                "bright entry",
                "bright completion",
            ],
            2,
        ),
        (
            "Transitioned",
            "Some(Dim)".to_owned(),
            vec!["bright handler", "bright exit"],
            0,
        ),
        (
            "Transitioned",
            "Some(Bright)".to_owned(),
            vec![
                "dim handler",
                "effect surge",
                "bright entry",
                "bright completion",
            ],
            2,
        ),
        (
            "Transitioned",
            "Some(Off)".to_owned(),
            vec![
                "bright handler",
                "powered handler",
                "bright exit",
                "powered exit",
            ],
            0,
        ),
        ("Discarded", "Some(Off)".to_owned(), vec!["off handler"], 0),
    ]
}

/// Sends `LAMP_SIGNALS` to a blocking lamp.
fn run_blocking_lamp() -> Vec<Observed> {
    use blocking_lamp::Lamp;

    let mut lines = Vec::new();
    let mut log = Log { lines: &mut lines };
    let mut machine = Lamp.state_machine().init(&mut log);
    let mut observed = Vec::new();

    assert!(log.lines.is_empty());

    for signal in LAMP_SIGNALS {
        let before = log.lines.len();
        let result = machine.handle(signal, &mut log);

        observed.push((
            describe(&result),
            format!("{:?}", machine.state()),
            log.lines[before..].to_vec(),
            0,
        ));
    }

    observed
}

/// Sends `LAMP_SIGNALS` to a suspending lamp.
fn run_suspending_lamp() -> Vec<Observed> {
    use suspending_lamp::Lamp;

    let mut lines = Vec::new();
    let mut log = Log { lines: &mut lines };
    let (mut machine, suspensions) = block_on(Lamp.state_machine().init(&mut log));
    let mut observed = Vec::new();

    assert!(log.lines.is_empty());
    assert_eq!(suspensions, 0);

    for signal in LAMP_SIGNALS {
        let before = log.lines.len();
        let (result, suspensions) = block_on(machine.handle(signal, &mut log));

        observed.push((
            describe(&result),
            format!("{:?}", machine.state()),
            log.lines[before..].to_vec(),
            suspensions,
        ));
    }

    observed
}

#[test]
fn blocking_lamp_runs_on_the_blocking_engine_and_writes_the_expected_lines() {
    let expected: Vec<Observed> = expected_lamp_run()
        .into_iter()
        .map(|(response, state, lines, _)| (response, state, lines, 0))
        .collect();

    assert_eq!(run_blocking_lamp(), expected);
}

// A machine with one `async fn` entry behavior runs on the awaitable engine
// and writes the same lines in the same order as its blocking twin. The
// futures of the entry behavior suspend the steps that enter `bright`, and no
// other step suspends.
#[test]
fn lamp_with_one_async_entry_behavior_has_the_trace_of_the_blocking_lamp() {
    let suspending = run_suspending_lamp();
    let lines = |run: &[Observed]| -> Vec<Vec<&'static str>> {
        run.iter().map(|(_, _, lines, _)| lines.clone()).collect()
    };

    assert_eq!(suspending, expected_lamp_run());
    assert_eq!(lines(&suspending), lines(&run_blocking_lamp()));
}

// MARK: Mixed machine

/// The error of the mixed machine.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Fault {
    /// The entry behavior of the failing state returns this error.
    Jammed,
}

/// A machine with an `async fn` for each kind of function that the engine
/// calls, next to plain functions of the same kinds. Each `async fn` suspends
/// once. The functions that take the context name its lifetimes in one case
/// and leave them anonymous in the others.
mod mixed {
    use super::*;

    pub struct Mixed;

    #[state_machine(
        initial = State::Idle,
        event = signal: Signal,
        context = log: Log<'ctx, 'data>,
        effect = Surge,
        error = Fault,
        recovery = recover,
        derive(Debug),
    )]
    impl Mixed {
        #[state(entry = idle_entry)]
        async fn idle(log: &mut Log<'_, '_>, signal: &Signal) -> Outcome<Self> {
            log.lines.push("idle handler");
            Pause(1).await;

            match signal {
                Signal::Press => Transition(State::Busy.into()).with(Surge),
                Signal::Hold => Transition(State::Faulty.into()),
                Signal::Release => Unhandled,
            }
        }

        #[state(exit = busy_exit, completion = busy_done)]
        fn busy(log: &mut Log<'_, '_>, signal: &Signal) -> Outcome<Self> {
            log.lines.push("busy handler");

            match signal {
                Signal::Release => Transition(State::Idle.into()),
                Signal::Press | Signal::Hold => Unhandled,
            }
        }

        #[state(entry = faulty_entry)]
        fn faulty() -> Outcome<Self> {
            Unhandled
        }

        fn idle_entry(log: &mut Log<'_, '_>) {
            log.lines.push("idle entry");
        }

        async fn busy_exit<'ctx, 'data: 'ctx>(log: &mut Log<'ctx, 'data>) -> Result<(), Fault> {
            log.lines.push("busy exit");
            Pause(1).await;

            Ok(())
        }

        async fn busy_done(log: &mut Log<'_, '_>) -> Outcome<Self> {
            log.lines.push("busy completion");
            Pause(1).await;

            Unhandled
        }

        fn faulty_entry(log: &mut Log<'_, '_>) -> Result<(), Fault> {
            log.lines.push("faulty entry");

            Err(Fault::Jammed)
        }

        #[effect]
        async fn apply(log: &mut Log<'_, '_>, surge: Surge) {
            let Surge = surge;

            log.lines.push("effect surge");
            Pause(1).await;
        }

        async fn recover(log: &mut Log<'_, '_>, fault: &Fault) -> Target<Self> {
            let Fault::Jammed = fault;

            log.lines.push("recover");
            Pause(1).await;

            State::Idle.into()
        }
    }
}

// Each call of an `async fn` is awaited, so that its suspension reaches the
// caller of the step. A call of a plain function adds none. The machine has an
// `async fn` for the handler, the exit behavior, the completion function, the
// effect function and the recovery function.
#[test]
fn mixed_machine_awaits_each_async_function_and_calls_each_plain_function() {
    use mixed::Mixed;

    let mut lines = Vec::new();
    let mut log = Log { lines: &mut lines };
    let (started, suspensions) = block_on(Mixed.state_machine().try_init(&mut log));
    let Ok(mut machine) = started else {
        panic!("the initial transition of the mixed machine has no function that fails");
    };
    let mut observed: Vec<Observed> = Vec::new();

    assert_eq!(log.lines.as_slice(), ["idle entry"]);
    assert_eq!(suspensions, 0);

    for signal in [Signal::Press, Signal::Release, Signal::Hold] {
        let before = log.lines.len();
        let (result, suspensions) = block_on(machine.handle(signal, &mut log));

        observed.push((
            describe(&result),
            format!("{:?}", machine.state()),
            log.lines[before..].to_vec(),
            suspensions,
        ));
    }

    assert_eq!(
        observed,
        vec![
            (
                "Transitioned",
                "Some(Busy)".to_owned(),
                vec!["idle handler", "effect surge", "busy completion"],
                3
            ),
            (
                "Transitioned",
                "Some(Idle)".to_owned(),
                vec!["busy handler", "busy exit", "idle entry"],
                1
            ),
            (
                "Recovered",
                "Some(Idle)".to_owned(),
                vec!["idle handler", "faulty entry", "recover", "idle entry"],
                2
            ),
        ]
    );
}

// MARK: Ordinary methods

/// A machine whose only `async fn` is an ordinary method.
mod quiet {
    use super::*;

    pub struct Quiet;

    #[state_machine(initial = State::Still, event = signal: Signal)]
    impl Quiet {
        #[state]
        fn still(signal: &Signal) -> Outcome<Self> {
            match signal {
                Signal::Press | Signal::Hold | Signal::Release => Unhandled,
            }
        }

        pub async fn settle(&self) -> u8 {
            Pause(1).await;

            7
        }
    }
}

// The method is no handler, no behavior and no effect function, so that the
// engine never calls it. The machine stays blocking, and its `init` returns the
// machine without a future.
#[test]
fn async_method_that_no_key_names_leaves_the_machine_blocking() {
    use quiet::Quiet;

    let machine: sotu::blocking::StateMachine<Quiet> = Quiet.state_machine().init(&mut ());

    assert_eq!(block_on(Quiet.settle()), (7, 1));
    assert!(machine.state().is_some());
}
