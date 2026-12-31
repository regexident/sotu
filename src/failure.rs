use core::fmt;

use crate::{Machine, Rejection};

/// The error of a behavior that failed during a transition, with the state
/// of the machine after the failure.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub struct Failed<E> {
    /// The error that the failing behavior returned. If more than one behavior
    /// fails in the step, this is the last error.
    pub error: E,

    /// Whether the machine recovered from the failure.
    ///
    /// If this is `true`, the machine is active. If this is `false`, the
    /// machine has no configuration and rejects events until a reset. It is
    /// then poisoned, or it is terminated if the recovery target ended it.
    pub recovered: bool,
}

/// The reason why a call to handle an event failed.
///
/// A machine with the error type [`Never`](crate::Never) has no value of the
/// variants other than [`Failure::Rejected`], because no function of the
/// machine can fail.
pub enum Failure<M: Machine> {
    /// The machine did not accept the event, because it ended or has no
    /// configuration.
    ///
    /// No function ran, and the event returns to the caller.
    Rejected {
        /// The event that the machine did not accept.
        event: M::Event,
        /// The reason why the machine did not accept the event.
        reason: Rejection,
    },

    /// A handler failed during selection.
    ///
    /// No further function ran, the configuration did not change and the
    /// machine stays active.
    Selection {
        /// The error that the function returned.
        error: M::Error,
        /// The event that was being selected.
        event: M::Event,
    },

    /// A completion function failed.
    ///
    /// The machine consumed the completion event and stays active in the
    /// state that it had entered.
    Completion {
        /// The error that the function returned.
        error: M::Error,
    },

    /// A behavior failed during a transition.
    ///
    /// The `recovered` field of the [`Failed`] value tells whether the
    /// machine recovered or has no configuration.
    Execution(Failed<M::Error>),
}

impl<M: Machine> fmt::Debug for Failure<M>
where
    M::Event: fmt::Debug,
    M::Error: fmt::Debug,
{
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Rejected { event, reason } => formatter
                .debug_struct("Rejected")
                .field("event", event)
                .field("reason", reason)
                .finish(),
            Self::Selection { error, event } => formatter
                .debug_struct("Selection")
                .field("error", error)
                .field("event", event)
                .finish(),
            Self::Completion { error } => formatter
                .debug_struct("Completion")
                .field("error", error)
                .finish(),
            Self::Execution(failed) => formatter.debug_tuple("Execution").field(failed).finish(),
        }
    }
}

#[cfg(test)]
mod tests;
