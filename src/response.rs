use core::fmt;

use crate::Machine;

/// The result of a call that handled one event without a failure.
///
/// The call returns after the run-to-completion step. A caller that keeps
/// deferred events dispatches them again after a call that returned
/// [`Response::Transitioned`].
#[must_use = "a deferred event is lost if the caller ignores the response"]
pub enum Response<M: Machine> {
    /// An internal transition fired.
    ///
    /// The configuration did not change.
    Consumed,

    /// A transition fired, and the machine is in a stable configuration.
    ///
    /// The configuration can differ from the one before the call.
    Transitioned,

    /// No transition was enabled, and no state deferred the event.
    Discarded,

    /// A state deferred the event.
    ///
    /// The configuration did not change. The event returns to the caller.
    Deferred(M::Event),

    /// The step terminated the machine.
    ///
    /// The termination of the machine tells how it ended.
    Terminated,
}

/// The way in which a root machine ended.
pub enum Termination<M: Machine> {
    /// The top region of the machine reached a final state.
    ///
    /// The machine ran no exit behavior.
    Completed,

    /// A transition went to an exit point of the machine.
    ///
    /// The machine ran every exit behavior before the effect of the
    /// transition.
    Exited(M::ExitPoint),

    /// A transition went to the terminate pseudostate.
    ///
    /// The machine ran the effect of the transition and no exit behavior.
    Terminated,
}

/// The reason why a machine did not accept an event.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub enum Rejection {
    /// The machine ended before the call.
    ///
    /// The termination of the machine tells how it ended. A reset puts the
    /// machine back to work.
    Terminated,

    /// The machine has no configuration and did not end.
    ///
    /// This is the case after a step that failed without recovery, after a
    /// step whose recovery failed, after an
    /// initial transition that failed or that ended at a vertex that the
    /// engine cannot enter, and after the caller dropped the future of an
    /// awaitable step.
    ///
    /// A reset puts the machine back to work.
    Poisoned,
}

impl<M: Machine> fmt::Debug for Response<M>
where
    M::Event: fmt::Debug,
{
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Consumed => formatter.write_str("Consumed"),
            Self::Transitioned => formatter.write_str("Transitioned"),
            Self::Discarded => formatter.write_str("Discarded"),
            Self::Deferred(event) => formatter.debug_tuple("Deferred").field(event).finish(),
            Self::Terminated => formatter.write_str("Terminated"),
        }
    }
}

impl<M: Machine> fmt::Debug for Termination<M>
where
    M::ExitPoint: fmt::Debug,
{
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Completed => formatter.write_str("Completed"),
            Self::Exited(exit_point) => formatter.debug_tuple("Exited").field(exit_point).finish(),
            Self::Terminated => formatter.write_str("Terminated"),
        }
    }
}

#[cfg(test)]
mod tests;
