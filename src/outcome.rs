use core::fmt;

use crate::{Machine, Target};

// sotu[impl am.internal-kind]
/// The answer of a function that handles an event or a completion event.
///
/// A handler gives one of these values to say what the state does with the
/// event. The trigger is the `match` on the event in the handler. The guard is
/// any condition in the handler.
///
/// The machine selects the first answer other than [`Outcome::Unhandled`],
/// starting at the active leaf and continuing outward to the containing
/// composite states.
pub enum Outcome<M: Machine> {
    /// An internal transition of this state is enabled and selected.
    ///
    /// The effect of the transition is the code that the handler already ran.
    /// No exit or entry behavior runs, and the configuration does not change.
    Handled,

    /// This state has no enabled transition for the event.
    ///
    /// The machine offers the event to the next containing state. If no
    /// state remains, the machine discards the event.
    Unhandled,

    /// This state defers the event.
    ///
    /// The selection ends, and no behavior runs. The call returns the event to
    /// the caller in [`Response::Deferred`](crate::Response::Deferred), and the
    /// configuration does not change.
    ///
    /// A state that is nearer to the active leaf has a higher priority. Its
    /// transition or [`Outcome::Handled`] hides the `Defer` of a containing
    /// state, and its `Defer` hides the transition of a containing state.
    ///
    /// The machine does not store the event. The caller stores it and sends it
    /// again after a call that returned
    /// [`Response::Transitioned`](crate::Response::Transitioned).
    Defer,

    /// An external transition from this state is enabled and selected.
    Transition(Target<M>),

    /// A local transition from this composite state is enabled and selected.
    ///
    /// If the target is properly inside this composite state, the machine
    /// does not exit and enter this state. Any other use of this variant is
    /// a logic error. A debug build asserts this, and a release build takes
    /// the transition as an external transition.
    LocalTransition(Target<M>),
}

impl<M: Machine> Outcome<M> {
    /// Returns this outcome with `effect` attached to its transition.
    ///
    /// The effect goes to the target of [`Outcome::Transition`] and of
    /// [`Outcome::LocalTransition`]. If the target already has an effect,
    /// `effect` replaces it.
    ///
    /// # Panics
    ///
    /// Panics in a debug build if this outcome is not a transition, because
    /// such an outcome has no target to carry an effect. A release build
    /// drops `effect` and returns this outcome unchanged.
    pub fn with(self, effect: M::Effect) -> Self {
        match self {
            Self::Transition(target) => Self::Transition(target.with(effect)),
            Self::LocalTransition(target) => Self::LocalTransition(target.with(effect)),
            outcome => {
                debug_assert!(
                    false,
                    "`Outcome::with` needs a `Transition` or a `LocalTransition`"
                );

                outcome
            }
        }
    }
}

impl<M: Machine> fmt::Debug for Outcome<M>
where
    M::State: fmt::Debug,
    M::CompositeState: fmt::Debug,
    M::Choice: fmt::Debug,
    M::SubmachineEntry: fmt::Debug,
    M::ExitPoint: fmt::Debug,
    M::Effect: fmt::Debug,
{
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Handled => formatter.write_str("Handled"),
            Self::Unhandled => formatter.write_str("Unhandled"),
            Self::Defer => formatter.write_str("Defer"),
            Self::Transition(target) => formatter.debug_tuple("Transition").field(target).finish(),
            Self::LocalTransition(target) => formatter
                .debug_tuple("LocalTransition")
                .field(target)
                .finish(),
        }
    }
}

#[cfg(test)]
mod tests;
