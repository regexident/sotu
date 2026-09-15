//! The awaitable engine behind the interface of the blocking engine.
//!
//! The scenario tests of the awaitable engine have the same names, steps and
//! expected values as the scenario tests of the blocking engine. This file
//! lets them call the awaitable wrappers as plain functions. Each function
//! polls the future of the wrapper until it completes, and each behavior call
//! suspends as often as the constant `SUSPENSIONS` of the including module
//! says.

use core::future::Future;
use core::ops::{Deref, DerefMut};
use std::vec::Vec;

use super::SUSPENSIONS;
use super::rig::{Call, Rig, Scenario, take_records};
use crate::awaitable::tests::pending;
use crate::awaitable::{self, Behavior};
use crate::{Failed, Failure, Never, Response, Termination};

/// Polls `future` until it completes, with the suspensions of the module.
fn block_on<F: Future>(future: F) -> F::Output {
    pending::block_on(SUSPENSIONS, future)
}

/// The shape of [`blocking::Uninitialized`](crate::blocking::Uninitialized),
/// on top of the awaitable one.
pub(super) struct Uninitialized<M: Behavior>(awaitable::Uninitialized<M>);

/// The shape of [`blocking::InitFailure`](crate::blocking::InitFailure), on top
/// of the awaitable one.
pub(super) struct InitFailure<M: Behavior> {
    pub(super) error: M::Error,
    pub(super) recovered: bool,
    pub(super) machine: StateMachine<M>,
}

/// The shape of [`blocking::StateMachine`](crate::blocking::StateMachine), on
/// top of the awaitable one.
pub(super) struct StateMachine<M: Behavior>(awaitable::StateMachine<M>);

impl<M: Behavior> Uninitialized<M> {
    pub(super) const fn new(machine: M) -> Self {
        Self(awaitable::Uninitialized::new(machine))
    }

    pub(super) fn try_init(
        self,
        context: &mut M::Context<'_, '_>,
    ) -> Result<StateMachine<M>, InitFailure<M>> {
        match block_on(self.0.try_init(context)) {
            Ok(machine) => Ok(StateMachine(machine)),
            Err(failure) => Err(InitFailure {
                error: failure.error,
                recovered: failure.recovered,
                machine: StateMachine(failure.machine),
            }),
        }
    }

    pub(super) fn resume(self, state: M::State) -> StateMachine<M> {
        StateMachine(self.0.resume(state))
    }

    pub(super) fn into_inner(self) -> M {
        self.0.into_inner()
    }
}

impl<M: Behavior<Error = Never>> Uninitialized<M> {
    pub(super) fn init(self, context: &mut M::Context<'_, '_>) -> StateMachine<M> {
        StateMachine(block_on(self.0.init(context)))
    }
}

impl<M: Behavior> StateMachine<M> {
    pub(super) fn handle(
        &mut self,
        event: impl Into<M::Event>,
        context: &mut M::Context<'_, '_>,
    ) -> Result<Response<M>, Failure<M>> {
        block_on(self.0.handle(event, context))
    }

    pub(super) fn state(&self) -> Option<&M::State> {
        self.0.state()
    }

    pub(super) fn termination(&self) -> Option<&Termination<M>> {
        self.0.termination()
    }

    pub(super) fn is_poisoned(&self) -> bool {
        self.0.is_poisoned()
    }

    pub(super) fn try_reset(
        &mut self,
        context: &mut M::Context<'_, '_>,
    ) -> Result<(), Failed<M::Error>> {
        block_on(self.0.try_reset(context))
    }

    pub(super) fn into_inner(self) -> M {
        self.0.into_inner()
    }
}

impl<M: Behavior<Error = Never>> StateMachine<M> {
    pub(super) fn reset(&mut self, context: &mut M::Context<'_, '_>) {
        block_on(self.0.reset(context));
    }
}

impl<M: Behavior> Deref for StateMachine<M> {
    type Target = M;

    fn deref(&self) -> &M {
        &self.0
    }
}

impl<M: Behavior> DerefMut for StateMachine<M> {
    fn deref_mut(&mut self) -> &mut M {
        &mut self.0
    }
}

/// Initializes a machine that cannot fail and returns it with its trace.
pub(super) fn init<S: Scenario>() -> (StateMachine<Rig<S, Never>>, Vec<Call>) {
    // The log of the records belongs to the thread, which can have run an
    // earlier test.
    drop(take_records());

    let mut trace = Vec::new();
    let machine = Uninitialized::new(Rig::new()).init(&mut trace);

    (machine, trace)
}

/// Initializes a machine that cannot fail and returns it with an empty trace,
/// so that the trace of a test starts with its first event.
pub(super) fn started<S: Scenario>() -> (StateMachine<Rig<S, Never>>, Vec<Call>) {
    let (machine, mut trace) = init::<S>();

    trace.clear();

    (machine, trace)
}
