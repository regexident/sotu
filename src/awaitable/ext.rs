use core::ops::ControlFlow;

#[cfg(doc)]
use crate::Outcome;
use crate::private::{Dispatched, Mounts, NodeOutcome, TransitionKind};
use crate::{Decision, StateOrSuperstate, StateTarget, Target};

use super::{IntoStateMachine, State, Superstate};

crate::hierarchy::owned_hierarchy_algorithms!();

/// Hierarchy methods for leaf states.
///
/// Implemented for every leaf state of every awaitable machine. Levels count
/// from the leaf: level `0` is the state itself and level `k` is the `k`-th
/// superstate above it.
pub trait StateExt<M: IntoStateMachine>: State<M> {
    /// Return the depth of this state, where a top-level state has depth 1.
    fn depth(&mut self) -> usize;

    /// Return how many levels an external transition from `self` to `target`
    /// exits and enters when the node at `handler_depth` handles it, as
    /// `(exit_levels, enter_levels)`.
    ///
    /// The boundary of the transition is determined by the handling node and
    /// the vertex that `target` names, which is its leaf or a composite node
    /// above it. A `handler_depth` of `0`, or one greater than the depth of
    /// `self`, names no handling node and takes `self` as the handling node.
    fn transition_path(
        &mut self,
        target: &mut StateTarget<M>,
        handler_depth: usize,
    ) -> (usize, usize);

    /// Return how many levels a local transition from `self` to `target`
    /// exits and enters when the node at `handler_depth` handles it, as
    /// `(exit_levels, enter_levels)`.
    ///
    /// A local transition leaves the handling node active. It exits every
    /// active node below the handling node and enters every node below it on
    /// the path to the leaf of `target`, even where the source and the target
    /// share nodes below the handling node.
    ///
    /// The transition is well-formed only when the handling node is a
    /// superstate of `self` and the vertex that `target` names lies strictly
    /// inside it. A `handler_depth` of `0`, or one greater than the depth of
    /// `self`, names no handling node and takes `self` as the handling node.
    ///
    /// # Panics
    ///
    /// In builds with debug assertions, panics if the transition is ill-formed.
    /// The message is `local transition from a leaf state` if the handling node
    /// is `self`, otherwise `local transition to a target outside its source` if
    /// the target vertex lies outside the handling node, otherwise `local
    /// transition to its own source` if the target vertex is the handling node.
    /// Without debug assertions an ill-formed transition returns what
    /// [`transition_path`](StateExt::transition_path) returns for the same
    /// arguments.
    fn local_transition_path(
        &mut self,
        target: &mut StateTarget<M>,
        handler_depth: usize,
    ) -> (usize, usize);

    /// Await the entry action of the node `level` levels above this state.
    ///
    /// Does nothing if `level` is not smaller than the depth of this state.
    fn enter_level<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut M,
        context: &mut M::Context<'ctx, 'data>,
        level: usize,
    ) -> impl Future<Output = ()>;

    /// Await the exit action of the node `level` levels above this state.
    ///
    /// Does nothing if `level` is not smaller than the depth of this state.
    fn exit_level<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut M,
        context: &mut M::Context<'ctx, 'data>,
        level: usize,
    ) -> impl Future<Output = ()>;

    /// Await the entry actions of the lowest `levels` levels, outermost
    /// first.
    fn enter<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut M,
        context: &mut M::Context<'ctx, 'data>,
        levels: usize,
    ) -> impl Future<Output = ()>;

    /// Await the exit actions of the lowest `levels` levels, innermost first.
    fn exit<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut M,
        context: &mut M::Context<'ctx, 'data>,
        levels: usize,
    ) -> impl Future<Output = ()>;

    /// Dispatch `event` along the active path, starting at this state.
    ///
    /// The event goes to this state and then up the chain of superstates for
    /// as long as nodes return [`Outcome::Super`]. The root's
    /// [`before_dispatch`](IntoStateMachine::before_dispatch) and
    /// [`after_dispatch`](IntoStateMachine::after_dispatch) hooks surround every
    /// dispatched node, in that order, and `after_dispatch` receives the event
    /// the node handed back. Each hook and handler is awaited before the next
    /// one starts.
    ///
    /// The first outcome other than [`Outcome::Super`] determines the returned
    /// [`Decision`]. Its [`target`](Decision::target) is `None` for
    /// [`Outcome::Handled`] and otherwise the target of the
    /// [`Outcome::Transition`] or [`Outcome::LocalTransition`], and
    /// [`is_local`](Decision::is_local) is `true` for a `LocalTransition` to a
    /// state target. Its [`handler_depth`](Decision::handler_depth) is the depth
    /// of the node that decided, except that a transition reports the depth of
    /// the node that handles it, which may lie above the node that returned it.
    /// A `Super` past the top-level node drops the event, which counts as
    /// handled: the decision has no target and a handler depth of `0`.
    ///
    /// A node that reports the event as not addressed to it is skipped without
    /// hooks or handler, and the event continues upward. A node at depth `d`
    /// that defers `mount_offset` levels up skips every node deeper than
    /// `d - mount_offset` without hooks, and dispatch continues normally at
    /// that depth. An offset of `d` or more skips every remaining node and drops
    /// the event in the same way.
    ///
    /// A final state is never dispatched: when [`State::is_final`] holds,
    /// dispatch starts at its superstate as if the state had returned
    /// [`Outcome::Super`], and no dispatch hook runs for the final state. A
    /// top-level final state therefore drops the event.
    fn handle<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut M,
        event: M::Event,
        context: &mut M::Context<'ctx, 'data>,
    ) -> impl Future<Output = Decision<M>>;
}

impl<M, S> StateExt<M> for S
where
    M: IntoStateMachine<State = S>,
    S: State<M>,
{
    fn depth(&mut self) -> usize {
        state_depth::<M>(self)
    }

    fn transition_path(
        &mut self,
        target: &mut StateTarget<M>,
        handler_depth: usize,
    ) -> (usize, usize) {
        target_transition_path::<M>(self, target, handler_depth, TransitionKind::External)
    }

    fn local_transition_path(
        &mut self,
        target: &mut StateTarget<M>,
        handler_depth: usize,
    ) -> (usize, usize) {
        target_transition_path::<M>(self, target, handler_depth, TransitionKind::Local)
    }

    async fn enter_level<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut M,
        context: &mut M::Context<'ctx, 'data>,
        level: usize,
    ) {
        if level == 0 {
            self.call_entry_action(shared_storage, context).await;
        } else if let Some(mut superstate) = superstate_at_level::<M>(self, level) {
            superstate.call_entry_action(shared_storage, context).await;
        }
    }

    async fn exit_level<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut M,
        context: &mut M::Context<'ctx, 'data>,
        level: usize,
    ) {
        if level == 0 {
            self.call_exit_action(shared_storage, context).await;
        } else if let Some(mut superstate) = superstate_at_level::<M>(self, level) {
            superstate.call_exit_action(shared_storage, context).await;
        }
    }

    async fn enter<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut M,
        context: &mut M::Context<'ctx, 'data>,
        levels: usize,
    ) {
        for level in (0..levels).rev() {
            self.enter_level(shared_storage, context, level).await;
        }
    }

    async fn exit<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut M,
        context: &mut M::Context<'ctx, 'data>,
        levels: usize,
    ) {
        for level in 0..levels {
            self.exit_level(shared_storage, context, level).await;
        }
    }

    async fn handle<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut M,
        event: M::Event,
        context: &mut M::Context<'ctx, 'data>,
    ) -> Decision<M> {
        let mut depth = state_depth::<M>(self);

        let (mut event, mut skip_to) = if self.is_final() {
            (event, None)
        } else {
            let (is_addressed, event) = self.__is_addressed(event);

            if is_addressed {
                shared_storage
                    .before_dispatch(StateOrSuperstate::State(&*self), &event, context)
                    .await;

                let Dispatched { outcome, event } =
                    self.__dispatch(shared_storage, event, context).await;

                shared_storage
                    .after_dispatch(StateOrSuperstate::State(&*self), &event, context)
                    .await;

                match resolve_node_outcome::<M>(outcome, depth) {
                    ControlFlow::Break(decision) => return decision,
                    ControlFlow::Continue(skip_to) => (event, skip_to),
                }
            } else {
                (event, None)
            }
        };

        // Each superstate is consumed to obtain its parent once its own
        // dispatch is complete, so the walk is a loop over one owned
        // superstate and the future never has to recurse.
        let mut current = self.superstate();

        while let Some(mut superstate) = current {
            depth -= 1;

            if skip_to.is_none_or(|resume_depth| depth <= resume_depth) {
                let (is_addressed, event_to_dispatch) = superstate.__is_addressed(event);

                (event, skip_to) = if is_addressed {
                    shared_storage
                        .before_dispatch(
                            StateOrSuperstate::Superstate(&superstate),
                            &event_to_dispatch,
                            context,
                        )
                        .await;

                    let Dispatched { outcome, event } = superstate
                        .__dispatch(shared_storage, event_to_dispatch, context)
                        .await;

                    shared_storage
                        .after_dispatch(StateOrSuperstate::Superstate(&superstate), &event, context)
                        .await;

                    match resolve_node_outcome::<M>(outcome, depth) {
                        ControlFlow::Break(decision) => return decision,
                        ControlFlow::Continue(skip_to) => (event, skip_to),
                    }
                } else {
                    (event_to_dispatch, None)
                };
            }

            current = superstate.superstate();
        }

        Decision::handled(0)
    }
}

/// Decide how dispatch proceeds after the node at `depth` returned `outcome`.
///
/// Breaks with the result of the dispatch, or continues with the depth at which
/// dispatch resumes above this node, where `None` names the parent.
fn resolve_node_outcome<M: IntoStateMachine>(
    outcome: NodeOutcome<M>,
    depth: usize,
) -> ControlFlow<Decision<M>, Option<usize>> {
    match outcome {
        NodeOutcome::Handled => ControlFlow::Break(Decision::handled(depth)),
        NodeOutcome::Super => ControlFlow::Continue(None),
        // An offset beyond the top names no handling node, which depth `0`
        // expresses to the transition path computations.
        NodeOutcome::Transition {
            target,
            kind: TransitionKind::Local,
            handler_offset,
            exits,
        } => ControlFlow::Break(Decision::transition(
            target.into(),
            true,
            depth.saturating_sub(handler_offset),
            exits,
        )),
        NodeOutcome::Transition {
            target,
            kind: TransitionKind::External,
            handler_offset,
            exits,
        } => ControlFlow::Break(Decision::transition(
            target.into(),
            false,
            depth.saturating_sub(handler_offset),
            exits,
        )),
        NodeOutcome::ExitPoint(exit_point, exits) => ControlFlow::Break(Decision::transition(
            Target::ExitPoint(exit_point),
            false,
            depth,
            exits,
        )),
        NodeOutcome::Terminate {
            exits,
            handler_offset,
        } => ControlFlow::Break(Decision::terminate(
            depth,
            handler_offset.map(|offset| depth.saturating_sub(offset)),
            exits,
        )),
        NodeOutcome::DeferToMount { mount_offset } if mount_offset >= depth => {
            ControlFlow::Break(Decision::handled(0))
        }
        NodeOutcome::DeferToMount { mount_offset } => {
            ControlFlow::Continue(Some(depth - mount_offset))
        }
    }
}

/// Return the superstate `level` levels above `state`, or `None` if the
/// hierarchy above `state` has fewer levels.
///
/// `level` must be at least 1. The chain is stepped synchronously before any
/// action is awaited, so the returned superstate is the only one alive.
fn superstate_at_level<M: IntoStateMachine>(
    state: &mut M::State,
    level: usize,
) -> Option<M::Superstate<'_>> {
    let mut superstate = state.superstate()?;

    for _ in 1..level {
        superstate = superstate.superstate()?;
    }

    Some(superstate)
}

/// Await the root's [`before_completion`](IntoStateMachine::before_completion)
/// hook on the node `level` levels above `state`, where level `0` is `state`
/// itself.
///
/// Does nothing if `level` is not smaller than the depth of `state`.
pub(crate) async fn before_completion_level<'ctx, 'data: 'ctx, M: IntoStateMachine>(
    state: &mut M::State,
    shared_storage: &mut M,
    context: &mut M::Context<'ctx, 'data>,
    level: usize,
) {
    if level == 0 {
        shared_storage
            .before_completion(StateOrSuperstate::State(&*state), context)
            .await;
    } else if let Some(superstate) = superstate_at_level::<M>(state, level) {
        shared_storage
            .before_completion(StateOrSuperstate::Superstate(&superstate), context)
            .await;
    }
}

/// Await the root's [`after_completion`](IntoStateMachine::after_completion)
/// hook on the node `level` levels above `state`, where level `0` is `state`
/// itself.
///
/// Does nothing if `level` is not smaller than the depth of `state`.
pub(crate) async fn after_completion_level<'ctx, 'data: 'ctx, M: IntoStateMachine>(
    state: &mut M::State,
    shared_storage: &mut M,
    context: &mut M::Context<'ctx, 'data>,
    level: usize,
) {
    if level == 0 {
        shared_storage
            .after_completion(StateOrSuperstate::State(&*state), context)
            .await;
    } else if let Some(superstate) = superstate_at_level::<M>(state, level) {
        shared_storage
            .after_completion(StateOrSuperstate::Superstate(&superstate), context)
            .await;
    }
}

/// Await the completion function of the node `level` levels above `state`,
/// where level `0` is `state` itself, and return the decision it took with
/// that node as the handling node.
///
/// A `level` that is not smaller than the depth of `state` names no node:
/// nothing runs, and the decision consumes the completion event.
pub(crate) async fn complete_level<'ctx, 'data: 'ctx, M: IntoStateMachine>(
    state: &mut M::State,
    shared_storage: &mut M,
    context: &mut M::Context<'ctx, 'data>,
    level: usize,
) -> Decision<M> {
    let leaf_depth = state_depth::<M>(state);

    let outcome = if level == 0 {
        state.__complete(shared_storage, context).await
    } else if let Some(mut superstate) = superstate_at_level::<M>(state, level) {
        superstate.__complete(shared_storage, context).await
    } else {
        NodeOutcome::Handled
    };

    Decision::completion(outcome, leaf_depth.saturating_sub(level))
}

/// Await the initial effect of the superstate `level` levels above `state`.
///
/// `level` must be at least 1. Does nothing if `level` is not smaller than the
/// depth of `state`.
pub(crate) async fn run_initial_effect_level<'ctx, 'data: 'ctx, M: IntoStateMachine>(
    state: &mut M::State,
    shared_storage: &mut M,
    context: &mut M::Context<'ctx, 'data>,
    level: usize,
) {
    if let Some(mut superstate) = superstate_at_level::<M>(state, level) {
        superstate
            .__run_initial_effect(shared_storage, context)
            .await;
    }
}

/// Merge the entry effects that the initial target of the superstate `level`
/// levels above `state` carries into `entries`.
///
/// `level` must be at least 1. Does nothing if `level` is not smaller than the
/// depth of `state`.
pub(crate) fn merge_initial_entries_level<M: IntoStateMachine>(
    state: &mut M::State,
    entries: &mut <M::Mounts as Mounts<M>>::Entries,
    level: usize,
) {
    if let Some(superstate) = superstate_at_level::<M>(state, level) {
        <M::Mounts as Mounts<M>>::merge_entries(entries, superstate.__initial_entries());
    }
}

/// Leave every superstate above `state` without running any exit action,
/// innermost first.
///
/// Each superstate releases what it owns, which is the instance of a mount
/// node, so the instances of nested mounts are released before the instances
/// that contain them. Each superstate is consumed to obtain its parent, and
/// nothing is awaited.
pub(crate) fn leave_silently<M: IntoStateMachine>(state: &mut M::State, shared_storage: &mut M) {
    let mut current = state.superstate();

    while let Some(mut superstate) = current {
        superstate.__leave_silently(shared_storage);

        current = superstate.superstate();
    }
}

/// Hierarchy queries for superstates.
///
/// Implemented for every superstate type of every awaitable machine.
pub trait SuperstateExt<M: IntoStateMachine>: Superstate<M> {
    /// Return the depth of this superstate, where a top-level superstate has
    /// depth 1.
    ///
    /// Counting the levels above this superstate consumes it, in the same way
    /// as [`Superstate::superstate`].
    fn depth(self) -> usize;
}

// The associated type `IntoStateMachine::Superstate<'sub>` can only be named
// where `M: 'sub` holds, so the impl has to carry that bound itself.
impl<'sub, M, S> SuperstateExt<M> for S
where
    M: IntoStateMachine<Superstate<'sub> = S>,
    M: 'sub,
    S: Superstate<M>,
{
    fn depth(self) -> usize {
        superstate_depth::<M>(self)
    }
}
