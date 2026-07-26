//! The values that the selection and the execution of a transition pass to
//! each other.
//!
//! The drivers of both modes call a behavior of the machine at the points where
//! UML runs it. The values that these calls produce and consume have no
//! behavior call in them, so they exist once.

use super::Region;
use crate::{CompositeNode, Machine, Outcome, Target, Termination};

/// The result of a selection that did not fail.
pub(crate) enum Selection<M: Machine> {
    /// No state answered, so the event is discarded.
    Discarded,

    /// A state ran an internal transition.
    Consumed,

    /// A state deferred the event.
    Deferred(M::Event),

    /// A state selected a transition of the kind `kind`. The transition leaves
    /// the vertex of the state that answered.
    Transition {
        answerer: Answerer<M>,
        kind: Kind,
        target: Target<M>,
    },
}

/// The state that answered an event with a transition.
pub(crate) enum Answerer<M: Machine> {
    /// The active leaf answered. The region is the one that contains the leaf.
    Leaf(Region<M>),

    /// A composite state that contains the active leaf answered.
    Composite(M::CompositeState),
}

impl<M: Machine> Answerer<M> {
    /// Returns the region that the vertex of the answering state belongs to.
    ///
    /// This is the region of the next composite state that the event goes to.
    pub(crate) fn region(&self) -> Region<M> {
        match self {
            Self::Leaf(region) => *region,
            Self::Composite(composite) => composite.parent(),
        }
    }
}

/// The kind of a transition that a state selected.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) enum Kind {
    /// The state answered [`Outcome::Transition`].
    External,

    /// The state answered [`Outcome::LocalTransition`].
    Local,
}

/// The failure of a handler during selection, with the event that the engine
/// was selecting for.
pub(crate) struct SelectionFailure<M: Machine> {
    pub(crate) error: M::Error,
    pub(crate) event: M::Event,
}

/// The failure of a function after the engine made a state the active leaf.
///
/// The two origins have different consequences. A failing completion function
/// leaves the machine in the leaf that it entered, and a failing function of
/// the transition that a completion function selected leaves the machine
/// without a configuration.
pub(crate) enum Interruption<E> {
    /// A completion function returned the error.
    Completion(E),

    /// The execution of a transition returned the error.
    Execution(E),
}

/// How a transition or a chain of completion transitions ended.
pub(crate) enum Conclusion<M: Machine> {
    /// The machine is in an active leaf and waits for the next event, or it has
    /// no configuration because a transition ended at a vertex that the driver
    /// cannot enter.
    Settled,

    /// The top region of the machine reached a final state.
    Completed,

    /// A transition left the machine through an exit point. The machine
    /// exited every state before it ran the effect of the transition. A parent
    /// of a submachine reads the exit point from this value.
    Exited(M::ExitPoint),

    /// A transition went to the terminate pseudostate. The machine ran no exit
    /// behavior. The leaf is the leaf that was active before the transition.
    Terminated,
}

impl<M: Machine> Conclusion<M> {
    /// Returns the termination that this conclusion causes for a root machine,
    /// or `None` if the machine stays active.
    pub(crate) fn into_termination(self) -> Option<Termination<M>> {
        match self {
            Self::Settled => None,
            Self::Completed => Some(Termination::Completed),
            Self::Exited(exit_point) => Some(Termination::Exited(exit_point)),
            Self::Terminated => Some(Termination::Terminated),
        }
    }
}
