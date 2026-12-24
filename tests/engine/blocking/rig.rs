//! The behaviors of the machines for the blocking driver.

use std::vec::Vec;

use sotu::blocking::Behavior;
use sotu::{Outcome, Target};

use crate::machine::{
    Call, Choice, Composite, Effect, Event, Node, Rig, RigError, Scenario, State,
};

mod chain;
mod data;
mod history_data;
mod reset_submachines;

/// Appends `call` to the trace and fails if the machine is set to fail on it.
fn record<S: Scenario, E: RigError>(
    machine: &Rig<S, E>,
    trace: &mut Vec<Call>,
    call: Call,
) -> Result<(), E> {
    trace.push(call);

    machine.result_of(call)
}

impl<S: Scenario, E: RigError> Behavior for Rig<S, E> {
    fn state_event(
        &mut self,
        state: &mut State,
        event: &Event,
        context: &mut Vec<Call>,
    ) -> Result<Outcome<Self>, E> {
        record(self, context, Call::StateEvent(*state))?;

        Ok(event.outcome(Node::State(*state)))
    }

    fn composite_event(
        &mut self,
        composite: Composite,
        event: &Event,
        context: &mut Vec<Call>,
    ) -> Result<Outcome<Self>, E> {
        record(self, context, Call::CompositeEvent(composite))?;

        Ok(event.outcome(Node::Composite(composite)))
    }

    fn state_exit(&mut self, state: &mut State, context: &mut Vec<Call>) -> Result<(), E> {
        record(self, context, Call::StateExit(*state))
    }

    fn composite_exit(&mut self, composite: Composite, context: &mut Vec<Call>) -> Result<(), E> {
        record(self, context, Call::CompositeExit(composite))
    }

    fn state_entry(&mut self, state: &mut State, context: &mut Vec<Call>) -> Result<(), E> {
        record(self, context, Call::StateEntry(*state))
    }

    fn composite_entry(&mut self, composite: Composite, context: &mut Vec<Call>) -> Result<(), E> {
        record(self, context, Call::CompositeEntry(composite))
    }

    fn state_completion(
        &mut self,
        state: &mut State,
        context: &mut Vec<Call>,
    ) -> Result<Outcome<Self>, E> {
        let Some(answer) = S::completion(Node::State(*state)) else {
            return Ok(Outcome::Unhandled);
        };

        record(self, context, Call::StateCompletion(*state))?;

        Ok(answer.outcome())
    }

    fn composite_completion(
        &mut self,
        composite: Composite,
        context: &mut Vec<Call>,
    ) -> Result<Outcome<Self>, E> {
        let Some(answer) = S::completion(Node::Composite(composite)) else {
            return Ok(Outcome::Unhandled);
        };

        record(self, context, Call::CompositeCompletion(composite))?;

        Ok(answer.outcome())
    }

    fn effect(&mut self, effect: Effect, context: &mut Vec<Call>) -> Result<(), E> {
        record(self, context, Call::Effect(effect))?;
        self.performed = Some(effect);

        Ok(())
    }

    fn choice(&mut self, choice: Choice, context: &mut Vec<Call>) -> Result<Target<Self>, E> {
        record(self, context, Call::Choice(choice))?;

        Ok(S::choice(choice, self.performed))
    }

    fn recovery(&mut self, error: &E, context: &mut Vec<Call>) -> Option<Target<Self>> {
        let target = S::recovery::<E>()?;

        context.push(Call::Recovery);
        self.recovered_from = Some(error.call());

        Some(target)
    }
}
