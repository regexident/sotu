//! The values that the selection and the execution of a transition pass to
//! each other, and the functions that decide on them without a behavior call.
//!
//! The drivers of both modes call a behavior of the machine at the points where
//! UML runs it. Everything that the drivers decide without such a call is in
//! this module, so that it exists once.
//!
//! The values that the engine of a child returns to an operation of a submachine
//! state are `pub` items of this private module. A public trait of
//! [`submachine`](crate::submachine) names them in its signatures. No path
//! reaches them from outside the crate.

use super::{Region, common_region, local_boundary, vertex_region};
use crate::child::discard_leaf;
use crate::submachine::Entrance;
use crate::target::Vertex;
use crate::{CompositeNode, Failed, Machine, Outcome, StateKind, StateNode, Target, Termination};

/// The result of a selection that did not fail.
pub(crate) enum Selection<M: Machine> {
    /// No state answered, so the event is discarded.
    Discarded,

    /// A state ran an internal transition.
    Consumed,

    /// A state deferred the event.
    Deferred,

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
pub struct SelectionFailure<M: Machine> {
    pub(crate) error: M::Error,
    pub(crate) event: M::Event,
}

/// The failure of a function after the engine made a state the active leaf.
///
/// The two origins have different consequences. A failing completion function
/// leaves the machine in the leaf that it entered, and a failing function of
/// the transition that a completion function selected leaves the machine
/// without a configuration.
pub enum Interruption<E> {
    /// A completion function returned the error.
    Completion(E),

    /// The execution of a transition returned the error.
    Execution(E),
}

impl<E> From<E> for Interruption<E> {
    /// Takes the error of a behavior as an execution failure, so that `?`
    /// converts it.
    fn from(error: E) -> Self {
        Self::Execution(error)
    }
}

/// The failure that a step reports after the machine tried to recover from a
/// failed transition.
pub(crate) enum Reported<E> {
    /// A behavior failed, and the machine recovered or is without a
    /// configuration.
    Execution(Failed<E>),

    /// A completion function failed while the machine entered the recovery
    /// target. The machine is active.
    Completion(E),
}

/// The result of one step of a machine that did not fail.
pub enum Stepped<M: Machine> {
    /// No state answered. The event returns to the caller.
    Discarded(M::Event),

    /// A state ran an internal transition.
    Consumed,

    /// A state deferred the event. The event returns to the caller.
    Deferred(M::Event),

    /// A state selected a transition and the machine ran it, with the
    /// completion events that it caused. The conclusion tells how it ended.
    Concluded(Conclusion<M>),
}

/// The failure of one step of a machine.
pub enum StepFailure<M: Machine> {
    /// A handler failed during selection. The configuration did not change.
    Selection(SelectionFailure<M>),

    /// A completion function failed. The machine is active in the state that it
    /// entered last.
    Completion(M::Error),

    /// A behavior failed during a transition, and the machine tried to
    /// recover.
    Execution(Recovery<M>),
}

/// How a machine stands after a behavior failed during a transition and the
/// machine tried to recover.
///
/// A completion function that fails while the machine enters the recovery
/// target is no value of this type, because the machine stays active and the
/// error of the completion function replaces the error for which the machine
/// recovered.
pub enum Recovery<M: Machine> {
    /// The machine entered the recovery target and is active. The error is the
    /// one for which the machine, or a child of the machine, recovered.
    Recovered(M::Error),

    /// The machine has no configuration. It had no recovery target, or a
    /// behavior failed while the machine entered the target. The error is the
    /// error of the behavior that failed last.
    Poisoned(M::Error),

    /// The recovery target ended the machine. The conclusion is never
    /// [`Conclusion::Settled`]. The error is the one for which the machine, or
    /// a child of the machine, recovered.
    Ended(M::Error, Conclusion<M>),
}

/// Returns the outcome of a recovery whose transition into the recovery target
/// ran as `result`.
///
/// `error` is the failure that made the machine recover. `leaf` is the leaf that
/// the transition left. If a behavior of the transition failed, the function
/// drops the configuration without exit behaviors, innermost first. The
/// transition is the one into the recovery target, or a completion transition
/// after it.
pub(crate) fn finish_recovery<M: Machine>(
    machine: &mut M,
    leaf: &mut Option<M::State>,
    error: M::Error,
    result: Result<Conclusion<M>, Interruption<M::Error>>,
) -> Result<Recovery<M>, M::Error> {
    match result {
        // A transition that ended at a vertex that the driver cannot enter
        // leaves no leaf.
        Ok(Conclusion::Settled) => Ok(match leaf.is_some() {
            true => Recovery::Recovered(error),
            false => Recovery::Poisoned(error),
        }),
        Ok(conclusion) => Ok(Recovery::Ended(error, conclusion)),
        Err(Interruption::Completion(error)) => Err(error),
        Err(Interruption::Execution(error)) => {
            discard_leaf(machine, leaf);

            Ok(Recovery::Poisoned(error))
        }
    }
}

/// Returns the failure of a step that applied the recovery of the machine.
///
/// A completion function that failed while the machine entered the recovery
/// target is a failure of a completion function.
pub(crate) fn failed<M: Machine>(recovery: Result<Recovery<M>, M::Error>) -> StepFailure<M> {
    match recovery {
        Ok(recovery) => StepFailure::Execution(recovery),
        Err(error) => StepFailure::Completion(error),
    }
}

/// How the transition that enters a machine or restores a history continues.
///
/// The deep restore of a submachine state is not a [`Target`]. A vertex for it
/// would add code to each machine, also to a machine without submachine states.
pub enum Resumption<M: Machine> {
    /// The segment continues with a target.
    Target(Target<M>),

    /// The segment ends at this submachine state, and the child of the state
    /// enters at its record.
    Child(M::State),
}

/// Where the walk of a segment ends.
pub(crate) enum WalkEnd<M: Machine> {
    /// The segment ends at this simple or final state.
    State(M::State),

    /// The segment ends at a submachine state.
    Submachine(Entrance<M>),

    /// The segment leaves the machine through this exit point.
    Exit(M::ExitPoint),

    /// The segment ends at the terminate pseudostate.
    Terminate,
}

// The order of the variants changes the size of the generated code. After a
// change of the order, run `scripts/size-report.sh` again.
/// How a transition or a chain of completion transitions ended.
pub enum Conclusion<M: Machine> {
    /// The machine is in an active leaf and waits for the next event, or it has
    /// no configuration because a transition ended at a vertex that the driver
    /// cannot enter.
    Settled,

    /// A transition left the machine through an exit point. The machine
    /// exited every state and ran the effect of the transition. A parent of a
    /// submachine reads the exit point from this value and maps it to a
    /// target. The leaf is the leaf that the transition exited, or `None` if it
    /// exited none. That leaf is not active.
    Exited(M::ExitPoint),

    /// A transition went to the terminate pseudostate. The machine ran no exit
    /// behavior, except for the exit of the child and of the submachine state
    /// that a continuation of a submachine state runs. The leaf is the leaf that
    /// was active before the transition, or `None` after such a continuation.
    Terminated,

    /// The top region of the machine reached a final state.
    Completed,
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

// uml[impl sm.trans.local-kind]
// uml[impl sm.trans.local-group-transition]
// uml[impl sm.meta.local-kind-literal]
// sotu[impl am.entry-behavior]
// sotu[impl illformed.local]
/// Returns the boundary of a transition from `answerer` to a vertex in the
/// region `target`.
///
/// The boundary of an external transition is the innermost region that
/// contains the region of `answerer` and `target`. The boundary of a local
/// transition is the answering composite state itself, so the transition
/// does not exit and enter this state. The composite states below it that
/// contain the active leaf are exited, and the entry runs from below it.
///
/// A local transition is well-formed if a composite state answered it and
/// properly contains the target vertex. A debug build asserts this. A release
/// build takes any other local transition as an external transition.
pub(crate) fn boundary<M: Machine>(
    answerer: &Answerer<M>,
    kind: Kind,
    target: Region<M>,
) -> Region<M> {
    if kind == Kind::Local {
        if let Answerer::Composite(source) = answerer
            && let Ok(boundary) = local_boundary::<M>(*source, target)
        {
            return boundary;
        }

        debug_assert!(
            false,
            "ill-formed local transition: the answering state must be a composite state that properly contains the target"
        );
    }

    common_region::<M>(answerer.region(), target)
}

/// Returns the boundary of the segment that starts at a choice in the region
/// `position` and goes to `target`.
///
/// The choice is in the region `position`, so the composite state of this
/// region and the composite states that contain it are active when the engine
/// calls the choice function. The boundary is the innermost region that
/// contains `position` and the region of the vertex of `target`. The engine
/// exits the composite states between `position` and the boundary before it
/// runs the effect of `target`.
///
/// A transition to the terminate pseudostate exits no state, so its boundary is
/// `position`.
pub(crate) fn choice_boundary<M: Machine>(position: Region<M>, target: &Target<M>) -> Region<M> {
    if matches!(target.vertex(), Vertex::Terminate) {
        return position;
    }

    common_region::<M>(position, vertex_region::<M>(target.vertex()))
}

// sotu[impl submachine.exit-terminate]
/// Returns the boundary of the transition from the submachine state in `leaf`
/// to `target`, after the child left through an exit point.
///
/// The transition is external with the submachine state as source. It starts in
/// the region of that state, so [`choice_boundary`] gives the boundary that it
/// gives for a choice in this region.
///
/// For the terminate pseudostate the boundary is that region too. The
/// submachine state exits, and the composite states that contain it stay as
/// they are, because the machine ends.
pub(crate) fn continuation_boundary<M: Machine>(
    leaf: &Option<M::State>,
    target: &Target<M>,
) -> Region<M> {
    let region = leaf.as_ref().and_then(|state| state.parent());

    choice_boundary::<M>(region, target)
}

/// Returns `true` if the leaf is a final state in the top region.
///
/// A parent asks this for the child of a submachine state. The child completes
/// the submachine state when it stays in such a final state.
pub(crate) fn completed<M: Machine>(leaf: &M::State) -> bool {
    leaf.kind() == StateKind::Final && leaf.parent().is_none()
}

// sotu[impl illformed.outcome+2]
/// Returns the target of the transition that a completion function selected,
/// or `None` if it selected none.
///
/// A completion event has no trigger, so a completion function can select a
/// transition or none. The answers [`Outcome::Handled`], [`Outcome::Defer`]
/// and [`Outcome::LocalTransition`] are logic errors. A debug build asserts
/// this. A release build takes each of them as [`Outcome::Unhandled`].
pub(crate) fn completion_target<M: Machine>(outcome: Outcome<M>) -> Option<Target<M>> {
    match outcome {
        Outcome::Transition(target) => Some(target),
        Outcome::Unhandled => None,
        Outcome::Handled | Outcome::Defer | Outcome::LocalTransition(_) => {
            debug_assert!(
                false,
                "ill-formed completion outcome: a completion function answers a transition or `Unhandled`"
            );

            None
        }
    }
}
