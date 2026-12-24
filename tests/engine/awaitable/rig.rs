//! The behaviors of the machines for the awaitable driver.
//!
//! Each behavior call suspends as often as the thread of the test asks, see
//! [`super::pending`]. A behavior that writes to a trace writes before it
//! suspends, so a behavior that suspends several times appears once.

use std::vec::Vec;

use sotu::awaitable::Behavior;
use sotu::{Outcome, Target};

use super::pending::suspend;
use crate::machine::{
    Call, Choice, Composite, Effect, Event, Node, Rig, RigError, Scenario, State,
};

mod chain;
mod data;
mod history_data;
mod reset_submachines;

/// Appends `call` to the trace, suspends as often as the test asks, and then
/// fails if the machine is set to fail on `call`.
///
/// The failure comes after the suspension, so a behavior can suspend before it
/// fails.
async fn record<S: Scenario, E: RigError>(
    machine: &Rig<S, E>,
    trace: &mut Vec<Call>,
    call: Call,
) -> Result<(), E> {
    trace.push(call);
    suspend().await;

    machine.result_of(call)
}

impl<S: Scenario, E: RigError> Behavior for Rig<S, E> {
    async fn state_event<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut State,
        event: &Event,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, E> {
        record(self, context, Call::StateEvent(*state)).await?;

        Ok(event.outcome(Node::State(*state)))
    }

    async fn composite_event<'ctx, 'data: 'ctx>(
        &mut self,
        composite: Composite,
        event: &Event,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, E> {
        record(self, context, Call::CompositeEvent(composite)).await?;

        Ok(event.outcome(Node::Composite(composite)))
    }

    async fn state_exit<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut State,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), E> {
        record(self, context, Call::StateExit(*state)).await
    }

    async fn composite_exit<'ctx, 'data: 'ctx>(
        &mut self,
        composite: Composite,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), E> {
        record(self, context, Call::CompositeExit(composite)).await
    }

    async fn state_entry<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut State,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), E> {
        record(self, context, Call::StateEntry(*state)).await
    }

    async fn composite_entry<'ctx, 'data: 'ctx>(
        &mut self,
        composite: Composite,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), E> {
        record(self, context, Call::CompositeEntry(composite)).await
    }

    async fn state_completion<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut State,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, E> {
        let Some(answer) = S::completion(Node::State(*state)) else {
            return Ok(Outcome::Unhandled);
        };

        record(self, context, Call::StateCompletion(*state)).await?;

        Ok(answer.outcome())
    }

    async fn composite_completion<'ctx, 'data: 'ctx>(
        &mut self,
        composite: Composite,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, E> {
        let Some(answer) = S::completion(Node::Composite(composite)) else {
            return Ok(Outcome::Unhandled);
        };

        record(self, context, Call::CompositeCompletion(composite)).await?;

        Ok(answer.outcome())
    }

    async fn effect<'ctx, 'data: 'ctx>(
        &mut self,
        effect: Effect,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), E> {
        record(self, context, Call::Effect(effect)).await?;
        self.performed = Some(effect);

        Ok(())
    }

    async fn choice<'ctx, 'data: 'ctx>(
        &mut self,
        choice: Choice,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Target<Self>, E> {
        record(self, context, Call::Choice(choice)).await?;

        Ok(S::choice(choice, self.performed))
    }

    async fn recovery<'ctx, 'data: 'ctx>(
        &mut self,
        error: &E,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Option<Target<Self>> {
        let target = S::recovery::<E>()?;

        context.push(Call::Recovery);
        suspend().await;
        self.recovered_from = Some(error.call());

        Some(target)
    }
}
