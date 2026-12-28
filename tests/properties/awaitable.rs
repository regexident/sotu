//! The system under test for the awaitable engine.
//!
//! The subject has the operations and the result types of the blocking
//! [`Subject`](crate::subject::Subject), so that the same tests drive both. It
//! polls each future with a waker that does nothing, and it sets how often the
//! fixture calls suspend from the payload of the step.

use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use sotu::Machine;
use sotu::awaitable::{Behavior, StateMachine, Uninitialized};

use crate::common::poll_counting;
use crate::harness::{Failing, Input, Log, discard_drops, pauses};
use crate::model::Description;
use crate::model::{Call, Configuration, Failed, Failure, Response, Step, Termination};
use crate::subject::{Fixture, Run, failure, response, termination};

/// How often each call of the initial transition suspends.
const START_PAUSES: usize = 2;

/// The outcome of a step whose future the caller polls a fixed number of times.
#[derive(Clone, Eq, PartialEq, Debug)]
pub enum Polled<T> {
    /// The future completed within the polls.
    Finished(T),
    /// The caller dropped the future before it completed. The trace holds the
    /// calls that started before the drop.
    Dropped(Vec<Call>),
}

/// Polls `future` at most `polls` times and then drops it. Returns its output
/// if it completed within the polls.
fn poll_cut<F: Future>(future: F, polls: usize) -> Option<F::Output> {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());

    for _ in 0..polls {
        if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
            return Some(output);
        }
    }

    None
}

/// A fixture machine with its awaitable engine, its context and the
/// description of its hierarchy.
pub struct AwaitableSubject<F: Fixture + Behavior> {
    machine: StateMachine<F>,
    log: Log,
    description: Description,
}

impl<F> AwaitableSubject<F>
where
    F: Fixture + Behavior + Machine<Context<'static, 'static> = Log>,
{
    /// Handles `input` like [`Run::send`], but polls the future at most `polls`
    /// times and then drops it.
    pub fn send_cut(&mut self, input: Input, polls: usize) -> Polled<Step<Response, Failure>> {
        self.log.begin(input, input.bits);
        self.log.set_pauses(pauses(input.bits));

        let result = poll_cut(self.machine.handle(input, &mut self.log), polls);
        let trace = self.log.finish();

        match result {
            Some(result) => Polled::Finished(Step {
                result: result.map(response).map_err(failure),
                trace,
            }),
            None => Polled::Dropped(trace),
        }
    }

    /// Calls `reset` like [`Run::reset`], but polls the future at most `polls`
    /// times and then drops it.
    pub fn reset_cut(&mut self, failing: Failing, polls: usize) -> Polled<Step<(), Failed>> {
        self.log.begin(Input::default(), failing.0);
        self.log.set_pauses(pauses(failing.0));

        let result = poll_cut(self.machine.try_reset(&mut self.log), polls);
        let trace = self.log.finish();

        match result {
            Some(result) => Polled::Finished(Step {
                result: result.map_err(|failed| Failed {
                    error: failed.error.0,
                    recovered: failed.recovered,
                }),
                trace,
            }),
            None => Polled::Dropped(trace),
        }
    }
}

impl<F> Run for AwaitableSubject<F>
where
    F: Fixture + Behavior + Machine<Context<'static, 'static> = Log>,
{
    type Fixture = F;

    fn start() -> (Self, Step<(), Failed>) {
        discard_drops();

        let mut log = Log::default();

        log.set_pauses(START_PAUSES);

        let (result, _) = poll_counting(Uninitialized::new(F::new()).try_init(&mut log));
        let trace = log.finish();
        let (machine, result) = match result {
            Ok(machine) => (machine, Ok(())),
            Err(failure) => (
                failure.machine,
                Err(Failed {
                    error: failure.error.0,
                    recovered: failure.recovered,
                }),
            ),
        };
        let subject = Self {
            machine,
            log,
            description: F::description(),
        };

        (subject, Step { result, trace })
    }

    fn send(&mut self, input: Input) -> Step<Response, Failure> {
        self.log.begin(input, input.bits);
        self.log.set_pauses(pauses(input.bits));

        let (result, _) = poll_counting(self.machine.handle(input, &mut self.log));
        let trace = self.log.finish();

        Step {
            result: result.map(response).map_err(failure),
            trace,
        }
    }

    fn reset(&mut self, failing: Failing) -> Step<(), Failed> {
        self.log.begin(Input::default(), failing.0);
        self.log.set_pauses(pauses(failing.0));

        let (result, _) = poll_counting(self.machine.try_reset(&mut self.log));
        let trace = self.log.finish();

        Step {
            result: result.map_err(|failed| Failed {
                error: failed.error.0,
                recovered: failed.recovered,
            }),
            trace,
        }
    }

    fn resume(self, configuration: &Configuration) -> Self {
        let Self {
            machine,
            log,
            description,
        } = self;
        let mut machine = machine.into_inner();

        // The child of a submachine state keeps its history in its field, and a
        // re-creation has no history.
        machine.reset_submachines();

        // The old leaf dropped its data, which the model does not report for a
        // re-creation.
        discard_drops();

        let state = machine.resumed(configuration);

        Self {
            machine: Uninitialized::new(machine).resume(state),
            log,
            description,
        }
    }

    fn is_poisoned(&self) -> bool {
        self.machine.is_poisoned()
    }

    fn configuration(&self) -> Option<Configuration> {
        Some(
            self.machine
                .configuration(&self.description, self.machine.state()?),
        )
    }

    fn termination(&self) -> Option<Termination> {
        self.machine.termination().map(termination::<F>)
    }
}
