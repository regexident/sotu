use core::ops::ControlFlow;

#[cfg(doc)]
use crate::Outcome;
use crate::private::{Dispatched, Mounts, NodeOutcome, TransitionKind};
use crate::{Decision, StateOrSuperstate, StateTarget, Target};

use super::{IntoStateMachine, State, Superstate};

crate::hierarchy::hierarchy_algorithms!();

/// Hierarchy queries and level-wise actions for leaf states.
///
/// Implemented for every leaf state of every machine. Levels count from the
/// leaf: level `0` is the state itself and level `k` is the `k`-th superstate
/// above it.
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

    /// Run the entry action of the node `level` levels above this state.
    ///
    /// Does nothing if `level` is not smaller than the depth of this state.
    fn enter_level<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut M,
        context: &mut M::Context<'ctx, 'data>,
        level: usize,
    );

    /// Run the exit action of the node `level` levels above this state.
    ///
    /// Does nothing if `level` is not smaller than the depth of this state.
    fn exit_level<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut M,
        context: &mut M::Context<'ctx, 'data>,
        level: usize,
    );

    /// Run the entry actions of the lowest `levels` levels, outermost first.
    fn enter<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut M,
        context: &mut M::Context<'ctx, 'data>,
        levels: usize,
    );

    /// Run the exit actions of the lowest `levels` levels, innermost first.
    fn exit<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut M,
        context: &mut M::Context<'ctx, 'data>,
        levels: usize,
    );

    /// Dispatch `event` along the active path, starting at this state.
    ///
    /// The event goes to this state and then up the chain of superstates for
    /// as long as nodes return [`Outcome::Super`]. The root's
    /// [`before_dispatch`](IntoStateMachine::before_dispatch) and
    /// [`after_dispatch`](IntoStateMachine::after_dispatch) hooks surround every
    /// dispatched node, in that order, and `after_dispatch` receives the event
    /// the node handed back.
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
    ) -> Decision<M>;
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

    fn enter_level<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut M,
        context: &mut M::Context<'ctx, 'data>,
        level: usize,
    ) {
        if level == 0 {
            self.call_entry_action(shared_storage, context);
        } else if let Some(mut superstate) = self.superstate() {
            enter_superstate_level::<M>(&mut superstate, shared_storage, context, level - 1);
        }
    }

    fn exit_level<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut M,
        context: &mut M::Context<'ctx, 'data>,
        level: usize,
    ) {
        if level == 0 {
            self.call_exit_action(shared_storage, context);
        } else if let Some(mut superstate) = self.superstate() {
            exit_superstate_level::<M>(&mut superstate, shared_storage, context, level - 1);
        }
    }

    fn enter<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut M,
        context: &mut M::Context<'ctx, 'data>,
        levels: usize,
    ) {
        for level in (0..levels).rev() {
            self.enter_level(shared_storage, context, level);
        }
    }

    fn exit<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut M,
        context: &mut M::Context<'ctx, 'data>,
        levels: usize,
    ) {
        for level in 0..levels {
            self.exit_level(shared_storage, context, level);
        }
    }

    fn handle<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut M,
        event: M::Event,
        context: &mut M::Context<'ctx, 'data>,
    ) -> Decision<M> {
        let depth = state_depth::<M>(self);

        let (event, skip_to) = if self.is_final() {
            (event, None)
        } else {
            let (is_addressed, event) = self.__is_addressed(event);

            if is_addressed {
                shared_storage.before_dispatch(StateOrSuperstate::State(&*self), &event, context);

                let Dispatched { outcome, event } = self.__dispatch(shared_storage, event, context);

                shared_storage.after_dispatch(StateOrSuperstate::State(&*self), &event, context);

                match resolve_node_outcome::<M>(outcome, depth) {
                    ControlFlow::Break(decision) => return decision,
                    ControlFlow::Continue(skip_to) => (event, skip_to),
                }
            } else {
                (event, None)
            }
        };

        match self.superstate() {
            Some(mut superstate) => dispatch_superstate::<M>(
                &mut superstate,
                shared_storage,
                event,
                context,
                depth - 1,
                skip_to,
            ),
            None => Decision::handled(0),
        }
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

/// Dispatch `event` to `superstate` at `depth` and then up its chain.
///
/// Nodes deeper than `skip_to` run neither hooks nor handlers. Each recursive
/// step borrows the parent from the node below it, so that node stays available
/// to its hooks and at most one borrow of the chain is live at each level.
fn dispatch_superstate<'ctx, 'data: 'ctx, M: IntoStateMachine>(
    superstate: &mut M::Superstate<'_>,
    shared_storage: &mut M,
    event: M::Event,
    context: &mut M::Context<'ctx, 'data>,
    depth: usize,
    skip_to: Option<usize>,
) -> Decision<M> {
    let (event, skip_to) = if skip_to.is_some_and(|resume_depth| depth > resume_depth) {
        (event, skip_to)
    } else {
        let (is_addressed, event) = superstate.__is_addressed(event);

        if is_addressed {
            shared_storage.before_dispatch(
                StateOrSuperstate::Superstate(&*superstate),
                &event,
                context,
            );

            let Dispatched { outcome, event } =
                superstate.__dispatch(shared_storage, event, context);

            shared_storage.after_dispatch(
                StateOrSuperstate::Superstate(&*superstate),
                &event,
                context,
            );

            match resolve_node_outcome::<M>(outcome, depth) {
                ControlFlow::Break(decision) => return decision,
                ControlFlow::Continue(skip_to) => (event, skip_to),
            }
        } else {
            (event, None)
        }
    };

    match superstate.superstate() {
        Some(mut parent) => dispatch_superstate::<M>(
            &mut parent,
            shared_storage,
            event,
            context,
            depth - 1,
            skip_to,
        ),
        None => Decision::handled(0),
    }
}

/// Run the completion of the node `level` levels above `state` and return the
/// decision it took, where level `0` is `state` itself.
///
/// The root's [`before_completion`](IntoStateMachine::before_completion) and
/// [`after_completion`](IntoStateMachine::after_completion) hooks surround the
/// completion function of the node. A `level` that is not smaller than the
/// depth of `state` names no node: nothing runs, and the decision consumes the
/// completion event.
pub(crate) fn complete_level<'ctx, 'data: 'ctx, M: IntoStateMachine>(
    state: &mut M::State,
    shared_storage: &mut M,
    context: &mut M::Context<'ctx, 'data>,
    level: usize,
) -> Decision<M> {
    let leaf_depth = state_depth::<M>(state);

    let outcome = if level == 0 {
        shared_storage.before_completion(StateOrSuperstate::State(&*state), context);

        let outcome = state.__complete(shared_storage, context);

        shared_storage.after_completion(StateOrSuperstate::State(&*state), context);

        outcome
    } else if let Some(mut superstate) = state.superstate() {
        complete_superstate_level::<M>(&mut superstate, shared_storage, context, level - 1)
    } else {
        NodeOutcome::Handled
    };

    Decision::completion(outcome, leaf_depth.saturating_sub(level))
}

/// Run the completion of the superstate `level` levels above `superstate`
/// between the root's completion hooks and return the outcome of its
/// completion function.
///
/// Returns [`NodeOutcome::Handled`] without running anything if no such
/// superstate exists.
fn complete_superstate_level<'ctx, 'data: 'ctx, M: IntoStateMachine>(
    superstate: &mut M::Superstate<'_>,
    shared_storage: &mut M,
    context: &mut M::Context<'ctx, 'data>,
    level: usize,
) -> NodeOutcome<M> {
    if level == 0 {
        shared_storage.before_completion(StateOrSuperstate::Superstate(&*superstate), context);

        let outcome = superstate.__complete(shared_storage, context);

        shared_storage.after_completion(StateOrSuperstate::Superstate(&*superstate), context);

        outcome
    } else if let Some(mut parent) = superstate.superstate() {
        complete_superstate_level::<M>(&mut parent, shared_storage, context, level - 1)
    } else {
        NodeOutcome::Handled
    }
}

/// Run the entry action of the superstate `level` levels above `superstate`.
fn enter_superstate_level<'ctx, 'data: 'ctx, M: IntoStateMachine>(
    superstate: &mut M::Superstate<'_>,
    shared_storage: &mut M,
    context: &mut M::Context<'ctx, 'data>,
    level: usize,
) {
    if level == 0 {
        superstate.call_entry_action(shared_storage, context);
    } else if let Some(mut parent) = superstate.superstate() {
        enter_superstate_level::<M>(&mut parent, shared_storage, context, level - 1);
    }
}

/// Run the exit action of the superstate `level` levels above `superstate`.
fn exit_superstate_level<'ctx, 'data: 'ctx, M: IntoStateMachine>(
    superstate: &mut M::Superstate<'_>,
    shared_storage: &mut M,
    context: &mut M::Context<'ctx, 'data>,
    level: usize,
) {
    if level == 0 {
        superstate.call_exit_action(shared_storage, context);
    } else if let Some(mut parent) = superstate.superstate() {
        exit_superstate_level::<M>(&mut parent, shared_storage, context, level - 1);
    }
}

/// Leave every superstate above `state` without running any exit action,
/// innermost first.
///
/// Each superstate releases what it owns, which is the instance of a mount
/// node, so the instances of nested mounts are released before the instances
/// that contain them.
pub(crate) fn leave_silently<M: IntoStateMachine>(state: &mut M::State, shared_storage: &mut M) {
    if let Some(mut superstate) = state.superstate() {
        leave_superstate_silently::<M>(&mut superstate, shared_storage);
    }
}

/// Leave `superstate` and every superstate above it without running any exit
/// action, innermost first.
fn leave_superstate_silently<M: IntoStateMachine>(
    superstate: &mut M::Superstate<'_>,
    shared_storage: &mut M,
) {
    superstate.__leave_silently(shared_storage);

    if let Some(mut parent) = superstate.superstate() {
        leave_superstate_silently::<M>(&mut parent, shared_storage);
    }
}

/// Hierarchy queries for superstates.
///
/// Implemented for every superstate type of every machine.
pub trait SuperstateExt<M: IntoStateMachine>: Superstate<M> {
    /// Return the depth of this superstate, where a top-level superstate has
    /// depth 1.
    fn depth(&mut self) -> usize;

    /// Dispatch `event` along the active path, starting at this superstate.
    ///
    /// Follows the rules of [`StateExt::handle`], with depths computed from
    /// this superstate. The first outcome other than [`Outcome::Super`]
    /// determines the [`target`](Decision::target),
    /// [`is_local`](Decision::is_local) and
    /// [`handler_depth`](Decision::handler_depth) of the returned
    /// [`Decision`], and a `Super` past the top-level node counts as handled,
    /// with no target and a handler depth of `0`.
    fn handle<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut M,
        event: M::Event,
        context: &mut M::Context<'ctx, 'data>,
    ) -> Decision<M>;
}

// The associated type `IntoStateMachine::Superstate<'sub>` can only be named
// where `M: 'sub` holds, so the impl has to carry that bound itself.
impl<'sub, M, S> SuperstateExt<M> for S
where
    M: IntoStateMachine<Superstate<'sub> = S>,
    M: 'sub,
    S: Superstate<M>,
{
    fn depth(&mut self) -> usize {
        superstate_depth::<M>(self)
    }

    fn handle<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut M,
        event: M::Event,
        context: &mut M::Context<'ctx, 'data>,
    ) -> Decision<M> {
        let depth = superstate_depth::<M>(self);

        dispatch_superstate::<M>(self, shared_storage, event, context, depth, None)
    }
}

/// Run the initial effect of the superstate `level` levels above `state`.
///
/// `level` must be at least 1. Does nothing if `level` is not smaller than the
/// depth of `state`.
pub(crate) fn run_initial_effect_level<'ctx, 'data: 'ctx, M: IntoStateMachine>(
    state: &mut M::State,
    shared_storage: &mut M,
    context: &mut M::Context<'ctx, 'data>,
    level: usize,
) {
    if let Some(mut superstate) = state.superstate() {
        run_superstate_initial_effect_level::<M>(
            &mut superstate,
            shared_storage,
            context,
            level - 1,
        );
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
    if let Some(mut superstate) = state.superstate() {
        merge_superstate_initial_entries_level::<M>(&mut superstate, entries, level - 1);
    }
}

/// Merge the entry effects that the initial target of the superstate `level`
/// levels above `superstate` carries into `entries`.
fn merge_superstate_initial_entries_level<M: IntoStateMachine>(
    superstate: &mut M::Superstate<'_>,
    entries: &mut <M::Mounts as Mounts<M>>::Entries,
    level: usize,
) {
    if level == 0 {
        <M::Mounts as Mounts<M>>::merge_entries(entries, superstate.__initial_entries());
    } else if let Some(mut parent) = superstate.superstate() {
        merge_superstate_initial_entries_level::<M>(&mut parent, entries, level - 1);
    }
}

/// Run the initial effect of the superstate `level` levels above `superstate`.
fn run_superstate_initial_effect_level<'ctx, 'data: 'ctx, M: IntoStateMachine>(
    superstate: &mut M::Superstate<'_>,
    shared_storage: &mut M,
    context: &mut M::Context<'ctx, 'data>,
    level: usize,
) {
    if level == 0 {
        superstate.__run_initial_effect(shared_storage, context);
    } else if let Some(mut parent) = superstate.superstate() {
        run_superstate_initial_effect_level::<M>(&mut parent, shared_storage, context, level - 1);
    }
}
