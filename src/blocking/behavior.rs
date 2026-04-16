use crate::{Machine, Outcome};

/// The functions of a machine that the blocking engine calls.
///
/// A type that implements `Behavior` is a [`Machine`] with the code that runs
/// when the engine enters a state or runs the effect of a transition. Each
/// function receives the machine itself, so it can read and change the data of
/// the machine, and the context of the call.
///
/// Each function returns a `Result` with the error type [`Machine::Error`].
/// If a function returns an error, the engine stops the step at once and calls
/// no further function of the machine. A machine with the error type
/// [`Never`](crate::Never) cannot fail, and the engine has no failure path
/// for it.
pub trait Behavior: Machine {
    /// Handles `event` in the leaf state `state`.
    ///
    /// The engine calls this function first when it selects a transition. The
    /// return value tells what the state does with the event. If it is
    /// [`Outcome::Unhandled`], the engine calls the function of the next
    /// containing composite state.
    ///
    /// The function receives the event by reference, because the engine keeps
    /// the event until the selection ends.
    ///
    /// The engine does not call this function if the leaf state is a final
    /// state, because a final state has no outgoing transition. The event goes
    /// to the containing composite state at once.
    fn state_event(
        &mut self,
        state: &mut Self::State,
        event: &Self::Event,
        context: &mut Self::Context<'_, '_>,
    ) -> Result<Outcome<Self>, Self::Error>;

    /// Handles `event` in the composite state `composite`.
    ///
    /// The engine calls this function if the leaf state and each composite
    /// state inside `composite` returned [`Outcome::Unhandled`]. Its other
    /// rules are the rules of [`Behavior::state_event`].
    fn composite_event(
        &mut self,
        composite: Self::CompositeState,
        event: &Self::Event,
        context: &mut Self::Context<'_, '_>,
    ) -> Result<Outcome<Self>, Self::Error>;

    /// Runs the entry behavior of the leaf state `state`.
    ///
    /// The engine makes `state` the active leaf before it calls this function.
    /// The default entry behavior does nothing.
    fn state_entry(
        &mut self,
        _state: &mut Self::State,
        _context: &mut Self::Context<'_, '_>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }

    /// Runs the entry behavior of the composite state `composite`.
    ///
    /// The default entry behavior does nothing.
    fn composite_entry(
        &mut self,
        _composite: Self::CompositeState,
        _context: &mut Self::Context<'_, '_>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }

    /// Runs the exit behavior of the leaf state `state`.
    ///
    /// The engine calls this function before it exits the composite states
    /// that contain `state`. It drops `state` after this function returns. The
    /// default exit behavior does nothing.
    fn state_exit(
        &mut self,
        _state: &mut Self::State,
        _context: &mut Self::Context<'_, '_>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }

    /// Runs the exit behavior of the composite state `composite`.
    ///
    /// The engine calls this function after the exit behavior of each state
    /// that is active inside `composite`. The default exit behavior does
    /// nothing.
    fn composite_exit(
        &mut self,
        _composite: Self::CompositeState,
        _context: &mut Self::Context<'_, '_>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }

    /// Answers the completion event of the leaf state `state`.
    ///
    /// The engine calls this function once, right after the entry behavior of
    /// `state` returned and `state` is the active leaf. The completion event
    /// of `state` is consumed by this call. The engine does not raise it again
    /// while `state` stays active.
    ///
    /// The completion function of a state is the guard and the target of its
    /// completion transition. Return [`Outcome::Transition`] to take the
    /// transition. The engine runs it with `state` as the source before the
    /// call to `init` or `handle` returns. Return [`Outcome::Unhandled`] if the
    /// guard of the transition is false.
    ///
    /// A completion event has no trigger, so [`Outcome::Handled`],
    /// [`Outcome::Defer`] and [`Outcome::LocalTransition`] are logic errors. A
    /// debug build asserts this. A release build takes each of them as
    /// [`Outcome::Unhandled`].
    ///
    /// The engine does not call this function for a final state. The default
    /// completion function answers [`Outcome::Unhandled`].
    fn state_completion(
        &mut self,
        _state: &mut Self::State,
        _context: &mut Self::Context<'_, '_>,
    ) -> Result<Outcome<Self>, Self::Error> {
        Ok(Outcome::Unhandled)
    }

    /// Answers the completion event of the composite state `composite`.
    ///
    /// The engine calls this function once, right after the region of
    /// `composite` reached a final state and that final state became the
    /// active leaf. The engine runs a returned transition with `composite` as
    /// the source. Its other rules are the rules of
    /// [`Behavior::state_completion`].
    ///
    /// The default completion function answers [`Outcome::Unhandled`]. In this
    /// case `composite` stays active in its final state.
    fn composite_completion(
        &mut self,
        _composite: Self::CompositeState,
        _context: &mut Self::Context<'_, '_>,
    ) -> Result<Outcome<Self>, Self::Error> {
        Ok(Outcome::Unhandled)
    }

    /// Runs `effect`, the effect that a transition carries.
    ///
    /// The engine calls this function at the point where UML runs the effect
    /// of the transition. The effect of a transition runs after the exit
    /// behaviors of the states that the transition leaves, and before the
    /// entry behaviors of the states that it enters. The engine does not call
    /// this function for a transition without an effect.
    fn effect(
        &mut self,
        effect: Self::Effect,
        context: &mut Self::Context<'_, '_>,
    ) -> Result<(), Self::Error>;
}
