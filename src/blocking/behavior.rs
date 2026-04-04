use crate::Machine;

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
