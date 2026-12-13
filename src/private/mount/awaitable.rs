//! The operations of the mounts of an awaitable parent.
//!
//! An awaitable parent reaches a mounted machine through the boundary type of
//! the mount, which implements [`AwaitableMount`] on top of [`Mount`]. The
//! boundary type states only what is specific to the mount: how the parent's
//! context becomes the child's, how the instance is installed, and how an exit
//! point of the child is answered. [`AwaitableMountOps`] then provides every
//! call that crosses the boundary.
//!
//! Every call into the child goes through [`AwaitableSubmachine`], which the
//! library implements for every submachine: an awaitable child answers
//! natively, and a blocking child answers with futures that are ready on their
//! first poll. One set of operations therefore serves children of either mode.
//!
//! Every call into the child's code runs as an [`AsyncContextOperation`]
//! through [`AwaitableMount::with_context`], which builds the child's context
//! inside the returned future. The child's borrow of the parent's context
//! lives across the awaits of the operation and ends when the operation
//! completes, before any parent code runs again. The operations are nameable
//! types instead of closures because an `AsyncFnOnce` bound can not express
//! the two lifetimes of a context.
//!
//! The mounts of a parent as a whole run their records through
//! [`AwaitableMountList`], with [`await_next_due_exit`] and
//! [`await_entry_effect`] as the entry points that a parent's own runner
//! methods delegate to. An effect leaves its record only after its call
//! completed, so a dropped future leaves the effect in place.

use super::{ChildExits, ExitPointHandled, ExitPointless, InnerExitStep, Mount, MountList, Route};
use crate::awaitable::IntoStateMachine;
use crate::event::SubEvent;
use crate::private::{
    Awaitable, AwaitableSubmachine, Dispatched, ExitPointlessSubmachine, ExitProgress, Mounts,
    NodeOutcome, RecordSum, Submachine, SubmachineContext, SubmachineSuperstate, TransitionPhase,
};
use crate::{Machine, Outcome, StateOrSuperstate, SubmachineNode};

// MARK: Awaitable Parents

/// A machine that implements `sotu::awaitable` and names its event through
/// [`Submachine`] as well.
pub trait AwaitableParent:
    Submachine<Mode = Awaitable> + IntoStateMachine<Event = <Self as Submachine>::Event>
{
}

impl<M> AwaitableParent for M where
    M: Submachine<Mode = Awaitable> + IntoStateMachine<Event = <M as Submachine>::Event>
{
}

// MARK: Context Operations

/// A call into a mounted machine that needs the machine's context.
///
/// The operation holds the borrowed instance, node and inputs of the call and
/// runs once, with the context that [`AwaitableMount::with_context`] builds
/// for the child. The returned future may hold the borrow of that context
/// across its awaits.
pub trait AsyncContextOperation<C: AwaitableSubmachine> {
    /// What the call resolves to.
    type Output;

    /// Run the call with the context of the child `C`.
    fn run<'ctx, 'data: 'ctx>(
        self,
        context: &mut SubmachineContext<'ctx, 'data, C>,
    ) -> impl Future<Output = Self::Output>;
}

// MARK: Awaitable Mounts

/// A [`Mount`] of an awaitable parent `P`.
pub trait AwaitableMount<P: AwaitableParent>: Mount<P, Child: AwaitableSubmachine> + Sized {
    /// What happens when the mounted machine leaves through an exit point:
    /// [`ExitPointless`] for a child without exit points and
    /// [`ExitPointHandled`] for a mount with an exit point handler.
    type ExitPoints: AwaitableExitPointPolicy<P, Self>;

    /// Fill the instance field of the mount in `storage` with a new child if it
    /// is vacant, and run the entry action of the mount node.
    ///
    /// An instance that the field already holds is kept.
    fn install<'ctx, 'data: 'ctx>(
        storage: &mut P,
        context: &mut SubmachineContext<'ctx, 'data, P>,
    ) -> impl Future<Output = ()>;

    /// Run `operation` with the child's context, which the mount builds from
    /// the parent's `context`.
    ///
    /// The child's context is dropped when the operation completes, so its
    /// borrow of the parent's context ends before any parent code runs again.
    fn with_context<'ctx, 'data: 'ctx, O: AsyncContextOperation<Self::Child>>(
        context: &mut SubmachineContext<'ctx, 'data, P>,
        operation: O,
    ) -> impl Future<Output = O::Output>;
}

// MARK: Exit Points

/// The exit point handler of a mount of an awaitable parent `P`.
pub trait AwaitableExitPointHandler<P: AwaitableParent>: Mount<P> {
    /// Call the handler of the mount with the exit point that the mounted
    /// machine left through.
    ///
    /// The handler is skipped as if it returned [`Outcome::Super`] while the
    /// instance field is vacant, if it takes the instance as an input.
    fn call_exit_point_handler<'ctx, 'data: 'ctx>(
        storage: &mut P,
        exit_point: <Self::Child as Machine>::ExitPoint,
        context: &mut SubmachineContext<'ctx, 'data, P>,
    ) -> impl Future<Output = Outcome<P>>;
}

/// The answer of a mount of `P` to an exit point of the machine that `B`
/// mounts.
pub trait AwaitableExitPointPolicy<P: AwaitableParent, B: Mount<P>> {
    /// Resolve to the outcome of the crossing of `exit_point`, which the child
    /// left through with the record `child_exits`.
    ///
    /// The visited child node lies `mount_offset` levels below the mount node.
    fn answer<'ctx, 'data: 'ctx>(
        storage: &mut P,
        exit_point: <B::Child as Machine>::ExitPoint,
        child_exits: ChildExits<B, P>,
        mount_offset: usize,
        context: &mut SubmachineContext<'ctx, 'data, P>,
    ) -> impl Future<Output = NodeOutcome<P>>
    where
        P::Mounts: MountList<P>,
        B::Position: Route<P, B, P::Mounts>;
}

impl<P: AwaitableParent, B: Mount<P>> AwaitableExitPointPolicy<P, B> for ExitPointless
where
    B::Child: ExitPointlessSubmachine,
{
    async fn answer<'ctx, 'data: 'ctx>(
        _storage: &mut P,
        exit_point: <B::Child as Machine>::ExitPoint,
        _child_exits: ChildExits<B, P>,
        _mount_offset: usize,
        _context: &mut SubmachineContext<'ctx, 'data, P>,
    ) -> NodeOutcome<P>
    where
        P::Mounts: MountList<P>,
        B::Position: Route<P, B, P::Mounts>,
    {
        match exit_point {}
    }
}

impl<P: AwaitableParent, B: AwaitableExitPointHandler<P>> AwaitableExitPointPolicy<P, B>
    for ExitPointHandled
{
    async fn answer<'ctx, 'data: 'ctx>(
        storage: &mut P,
        exit_point: <B::Child as Machine>::ExitPoint,
        child_exits: ChildExits<B, P>,
        mount_offset: usize,
        context: &mut SubmachineContext<'ctx, 'data, P>,
    ) -> NodeOutcome<P>
    where
        P::Mounts: MountList<P>,
        B::Position: Route<P, B, P::Mounts>,
    {
        match B::call_exit_point_handler(storage, exit_point, context).await {
            Outcome::Super => NodeOutcome::DeferToMount { mount_offset },
            answer => {
                let mut outcome = NodeOutcome::from(answer).with_handler_offset(mount_offset);

                if let NodeOutcome::Transition { exits, .. }
                | NodeOutcome::ExitPoint(_, exits)
                | NodeOutcome::Terminate { exits, .. } = &mut outcome
                {
                    <P::Mounts as MountList<P>>::set_inner_exits(
                        exits,
                        <B::Position as Route<P, B, P::Mounts>>::inner_exits(child_exits),
                    );
                }

                outcome
            }
        }
    }
}

// MARK: Child Types

/// The leaf state type of the machine that the mount `B` mounts in `P`.
type ChildState<B, P> = <<B as Mount<P>>::Child as Machine>::State;

/// The event type of the machine that the mount `B` mounts in `P`.
type ChildEvent<B, P> = <<B as Mount<P>>::Child as Submachine>::Event;

/// The event type of the parent `P`.
type ParentEvent<P> = <P as Submachine>::Event;

/// A node of the machine that the mount `B` mounts in `P`, as the superstate
/// of `P` holds it.
type ChildNode<'sub, B, P> = SubmachineNode<SubmachineSuperstate<'sub, <B as Mount<P>>::Child>>;

// MARK: Mount Operations

/// The calls of an awaitable parent across a mount boundary.
///
/// The trait is implemented for every [`AwaitableMount`]. The operations that
/// lift records require the mount set of `P` to be a [`MountList`] in which the
/// mount sits at its [`Position`](Mount::Position), so that every other
/// operation carries no record bound.
///
/// The operations that call the child return futures, and the ones that only
/// inspect the child's states and superstates stay synchronous. Walking up the
/// superstates consumes each one, so that a future never holds more than one
/// superstate of a chain.
pub trait AwaitableMountOps<P: AwaitableParent>: AwaitableMount<P> {
    /// Return the depth of the child's `state` inside the child.
    fn state_depth(state: &mut ChildState<Self, P>) -> usize {
        <Self::Child as AwaitableSubmachine>::state_depth(state)
    }

    /// Return whether the child's `state` is addressed by `event`, together
    /// with `event`.
    ///
    /// A state is addressed exactly when the child accepts the event and the
    /// state itself reports it as addressed.
    fn state_is_addressed(
        state: &ChildState<Self, P>,
        event: ParentEvent<P>,
    ) -> (bool, ParentEvent<P>) {
        match <ChildEvent<Self, P> as SubEvent<ParentEvent<P>>>::project(event) {
            Ok(child_event) => {
                let (addressed, child_event) =
                    <Self::Child as AwaitableSubmachine>::state_is_addressed(state, child_event);

                (addressed, child_event.embed())
            }
            Err(event) => (false, event),
        }
    }

    /// Return whether the child's `superstate` is addressed by `event`,
    /// together with `event`.
    fn superstate_is_addressed<'sub>(
        superstate: &SubmachineSuperstate<'sub, Self::Child>,
        event: ParentEvent<P>,
    ) -> (bool, ParentEvent<P>)
    where
        Self::Child: 'sub,
    {
        match <ChildEvent<Self, P> as SubEvent<ParentEvent<P>>>::project(event) {
            Ok(child_event) => {
                let (addressed, child_event) =
                    <Self::Child as AwaitableSubmachine>::superstate_is_addressed(
                        superstate,
                        child_event,
                    );

                (addressed, child_event.embed())
            }
            Err(event) => (false, event),
        }
    }

    /// Dispatch `event` to the child's `state` alone and resolve to its outcome
    /// as seen from `P`.
    ///
    /// The child's dispatch hooks surround the state, so they nest inside the
    /// hooks of every enclosing machine. Without an instance, or when the
    /// projection of `event` fails, the remaining child nodes are skipped by
    /// deferring to the mount node, which lies as many levels above `state`
    /// as `state` is deep inside the child. An exit point of the child is
    /// answered by the policy of the mount.
    fn dispatch_state<'ctx, 'data: 'ctx>(
        state: &mut ChildState<Self, P>,
        storage: &mut P,
        event: ParentEvent<P>,
        context: &mut SubmachineContext<'ctx, 'data, P>,
    ) -> impl Future<Output = Dispatched<P, ParentEvent<P>>>
    where
        P::Mounts: MountList<P>,
        Self::Position: Route<P, Self, P::Mounts>,
    {
        async move {
            let mount_offset = Self::state_depth(state);

            let Some(instance) = Self::instance(storage) else {
                return Dispatched {
                    outcome: NodeOutcome::DeferToMount { mount_offset },
                    event,
                };
            };

            let child_event =
                match <ChildEvent<Self, P> as SubEvent<ParentEvent<P>>>::project(event) {
                    Ok(child_event) => child_event,
                    Err(event) => {
                        return Dispatched {
                            outcome: NodeOutcome::DeferToMount { mount_offset },
                            event,
                        };
                    }
                };

            Self::with_context(
                context,
                DispatchHook {
                    instance: &mut *instance,
                    node: StateOrSuperstate::State(&*state),
                    event: &child_event,
                    phase: DispatchPhase::Before,
                },
            )
            .await;

            let Dispatched {
                outcome,
                event: child_event,
            } = Self::with_context(
                context,
                DispatchState {
                    instance: &mut *instance,
                    state: &mut *state,
                    event: child_event,
                },
            )
            .await;

            Self::with_context(
                context,
                DispatchHook {
                    instance,
                    node: StateOrSuperstate::State(&*state),
                    event: &child_event,
                    phase: DispatchPhase::After,
                },
            )
            .await;

            let event = child_event.embed();

            match outcome.lift::<P, Self>() {
                Ok(outcome) => Dispatched { outcome, event },
                Err((exit_point, child_exits)) => Dispatched {
                    outcome: <Self::ExitPoints as AwaitableExitPointPolicy<P, Self>>::answer(
                        storage,
                        exit_point,
                        child_exits,
                        mount_offset,
                        context,
                    )
                    .await,
                    event,
                },
            }
        }
    }

    /// Dispatch `event` to the child's `superstate` alone and resolve to its
    /// outcome as seen from `P`.
    ///
    /// It follows the rules of [`dispatch_state`](AwaitableMountOps::dispatch_state),
    /// with the depth of `superstate` inside the child as the distance to the
    /// mount node.
    fn dispatch_superstate<'sub, 'ctx, 'data: 'ctx>(
        superstate: &mut SubmachineSuperstate<'sub, Self::Child>,
        storage: &mut P,
        event: ParentEvent<P>,
        context: &mut SubmachineContext<'ctx, 'data, P>,
    ) -> impl Future<Output = Dispatched<P, ParentEvent<P>>>
    where
        Self::Child: 'sub,
        P::Mounts: MountList<P>,
        Self::Position: Route<P, Self, P::Mounts>,
    {
        async move {
            let mount_offset = <Self::Child as AwaitableSubmachine>::superstate_depth(superstate);

            let Some(instance) = Self::instance(storage) else {
                return Dispatched {
                    outcome: NodeOutcome::DeferToMount { mount_offset },
                    event,
                };
            };

            let child_event =
                match <ChildEvent<Self, P> as SubEvent<ParentEvent<P>>>::project(event) {
                    Ok(child_event) => child_event,
                    Err(event) => {
                        return Dispatched {
                            outcome: NodeOutcome::DeferToMount { mount_offset },
                            event,
                        };
                    }
                };

            Self::with_context(
                context,
                DispatchHook {
                    instance: &mut *instance,
                    node: StateOrSuperstate::Superstate(&*superstate),
                    event: &child_event,
                    phase: DispatchPhase::Before,
                },
            )
            .await;

            let Dispatched {
                outcome,
                event: child_event,
            } = Self::with_context(
                context,
                DispatchSuperstate {
                    instance: &mut *instance,
                    superstate: &mut *superstate,
                    event: child_event,
                },
            )
            .await;

            Self::with_context(
                context,
                DispatchHook {
                    instance,
                    node: StateOrSuperstate::Superstate(&*superstate),
                    event: &child_event,
                    phase: DispatchPhase::After,
                },
            )
            .await;

            let event = child_event.embed();

            match outcome.lift::<P, Self>() {
                Ok(outcome) => Dispatched { outcome, event },
                Err((exit_point, child_exits)) => Dispatched {
                    outcome: <Self::ExitPoints as AwaitableExitPointPolicy<P, Self>>::answer(
                        storage,
                        exit_point,
                        child_exits,
                        mount_offset,
                        context,
                    )
                    .await,
                    event,
                },
            }
        }
    }

    /// Run the entry action of the child's `state` on the mounted instance,
    /// if there is one.
    fn enter_state<'ctx, 'data: 'ctx>(
        state: &mut ChildState<Self, P>,
        storage: &mut P,
        context: &mut SubmachineContext<'ctx, 'data, P>,
    ) -> impl Future<Output = ()> {
        async move {
            if let Some(instance) = Self::instance(storage) {
                Self::with_context(context, EnterState { instance, state }).await;
            }
        }
    }

    /// Run the exit action of the child's `state` on the mounted instance, if
    /// there is one.
    fn exit_state<'ctx, 'data: 'ctx>(
        state: &mut ChildState<Self, P>,
        storage: &mut P,
        context: &mut SubmachineContext<'ctx, 'data, P>,
    ) -> impl Future<Output = ()> {
        async move {
            if let Some(instance) = Self::instance(storage) {
                Self::with_context(context, ExitState { instance, state }).await;
            }
        }
    }

    /// Run the entry action of `node`.
    ///
    /// The mount node installs the instance, and a superstate of the child runs
    /// its own entry action on the mounted instance.
    fn enter_superstate<'sub, 'ctx, 'data: 'ctx>(
        node: &mut ChildNode<'sub, Self, P>,
        storage: &mut P,
        context: &mut SubmachineContext<'ctx, 'data, P>,
    ) -> impl Future<Output = ()>
    where
        Self::Child: 'sub,
    {
        async move {
            match node {
                SubmachineNode::Mount => Self::install(storage, context).await,
                SubmachineNode::Inner(superstate) => {
                    if let Some(instance) = Self::instance(storage) {
                        Self::with_context(
                            context,
                            EnterSuperstate {
                                instance,
                                superstate,
                            },
                        )
                        .await;
                    }
                }
            }
        }
    }

    /// Run the exit action of `node`.
    ///
    /// A superstate of the child runs its own exit action on the mounted
    /// instance, and the mount node releases the instance.
    fn exit_superstate<'sub, 'ctx, 'data: 'ctx>(
        node: &mut ChildNode<'sub, Self, P>,
        storage: &mut P,
        context: &mut SubmachineContext<'ctx, 'data, P>,
    ) -> impl Future<Output = ()>
    where
        Self::Child: 'sub,
    {
        async move {
            match node {
                SubmachineNode::Mount => Self::release(storage),
                SubmachineNode::Inner(superstate) => {
                    if let Some(instance) = Self::instance(storage) {
                        Self::with_context(
                            context,
                            ExitSuperstate {
                                instance,
                                superstate,
                            },
                        )
                        .await;
                    }
                }
            }
        }
    }

    /// Leave `node` without running its exit action.
    ///
    /// The mount node releases the instance, and a superstate of the child
    /// leaves silently on the mounted instance, so that the instances of nested
    /// mounts are released as well. Nothing is awaited.
    fn leave_silently<'sub>(node: &mut ChildNode<'sub, Self, P>, storage: &mut P)
    where
        Self::Child: 'sub,
    {
        match node {
            SubmachineNode::Mount => Self::release(storage),
            SubmachineNode::Inner(superstate) => {
                if let Some(instance) = Self::instance(storage) {
                    <Self::Child as AwaitableSubmachine>::leave_superstate_silently(
                        superstate, instance,
                    );
                }
            }
        }
    }

    /// Return the superstate of `P` that encloses the child's `state`.
    ///
    /// The superstate holds the child's superstate, or the mount node if
    /// `state` lies at the top level of the child. It is always `Some`,
    /// because the mount node encloses every state of the child.
    fn state_superstate<'sub>(
        state: &'sub mut ChildState<Self, P>,
    ) -> Option<SubmachineSuperstate<'sub, P>>
    where
        P: 'sub,
        Self::Child: 'sub,
    {
        let node = match <Self::Child as AwaitableSubmachine>::state_superstate(state) {
            Some(superstate) => SubmachineNode::Inner(superstate),
            None => SubmachineNode::Mount,
        };

        Some(Self::wrap_superstate(node))
    }

    /// Return whether `first` and `second` are the same leaf state of the
    /// child.
    fn same_state(first: &ChildState<Self, P>, second: &ChildState<Self, P>) -> bool {
        <Self::Child as AwaitableSubmachine>::state_same(first, second)
    }

    /// Consume the child's `superstate` and return the superstate of `P` that
    /// encloses it, moving the storage that `superstate` borrows into it.
    ///
    /// The superstate holds the child's parent of `superstate`, or the mount
    /// node if `superstate` lies at the top level of the child. It is always
    /// `Some`, because the mount node encloses every superstate of the child.
    fn superstate_parent<'sub>(
        superstate: SubmachineSuperstate<'sub, Self::Child>,
    ) -> Option<SubmachineSuperstate<'sub, P>>
    where
        P: 'sub,
        Self::Child: 'sub,
    {
        let node = match <Self::Child as AwaitableSubmachine>::superstate_parent(superstate) {
            Some(parent) => SubmachineNode::Inner(parent),
            None => SubmachineNode::Mount,
        };

        Some(Self::wrap_superstate(node))
    }

    /// Return whether `first` and `second` are the same node of the mount.
    ///
    /// The mount node is the same node as itself, and two superstates of the
    /// child are the same node exactly when the child says so.
    fn same_superstate<'first, 'second>(
        first: &ChildNode<'first, Self, P>,
        second: &ChildNode<'second, Self, P>,
    ) -> bool
    where
        Self::Child: 'first + 'second,
    {
        match (first, second) {
            (SubmachineNode::Mount, SubmachineNode::Mount) => true,
            (SubmachineNode::Inner(first), SubmachineNode::Inner(second)) => {
                <Self::Child as AwaitableSubmachine>::superstate_same(first, second)
            }
            _ => false,
        }
    }

    /// Return the depth of `node` inside `P`, counting itself.
    ///
    /// The mount node has the depth of the mount, and a superstate of the child
    /// lies as many levels below it as it is deep inside the child.
    fn superstate_depth<'sub>(node: &ChildNode<'sub, Self, P>) -> usize
    where
        Self::Child: 'sub,
    {
        match node {
            SubmachineNode::Mount => Self::DEPTH,
            SubmachineNode::Inner(superstate) => {
                Self::DEPTH + <Self::Child as AwaitableSubmachine>::superstate_depth(superstate)
            }
        }
    }

    /// Run the initial effect of `node`.
    ///
    /// Entering the mount node through its initial transition takes the initial
    /// transition of the child, and a superstate of the child takes its own.
    /// Both run through the effect handler of the child, and are skipped
    /// without an instance.
    fn run_initial_effect<'sub, 'ctx, 'data: 'ctx>(
        node: &mut ChildNode<'sub, Self, P>,
        storage: &mut P,
        context: &mut SubmachineContext<'ctx, 'data, P>,
    ) -> impl Future<Output = ()>
    where
        Self::Child: 'sub,
    {
        async move {
            let Some(instance) = Self::instance(storage) else {
                return;
            };

            match node {
                SubmachineNode::Mount => {
                    Self::with_context(context, MachineInitialEffect { instance }).await;
                }
                SubmachineNode::Inner(superstate) => {
                    Self::with_context(
                        context,
                        SuperstateInitialEffect {
                            instance,
                            superstate,
                        },
                    )
                    .await;
                }
            }
        }
    }

    /// Return the number of nested mounted instances that a transition from
    /// the child's `source` to `target` stays inside when it exits
    /// `exit_levels` levels.
    ///
    /// The transition retains the mount node exactly when it exits no more
    /// levels than `source` lies deep inside the child, so the mount node is a
    /// common ancestor of source and target that is neither exited nor entered.
    /// That instance counts once, and the child counts the instances below it.
    fn internal_transition_nesting(
        source: &mut ChildState<Self, P>,
        target: &mut ChildState<Self, P>,
        exit_levels: usize,
    ) -> usize {
        if exit_levels <= Self::state_depth(source) {
            1 + <Self::Child as AwaitableSubmachine>::internal_transition_nesting(
                source,
                target,
                exit_levels,
            )
        } else {
            0
        }
    }

    /// Run the transition hooks of the mounted instances that a transition
    /// from the child's `source` to `target` stays inside.
    ///
    /// `nesting` is the value of
    /// [`internal_transition_nesting`](AwaitableMountOps::internal_transition_nesting)
    /// for the same transition. Level `1` runs the hook that `phase` selects on
    /// the instance of this mount, and each deeper level is handed to the child
    /// with one level less. Nothing runs if the transition exits the mount
    /// node, or without an instance.
    fn internal_transition_hook<'ctx, 'data: 'ctx>(
        source: &mut ChildState<Self, P>,
        target: &mut ChildState<Self, P>,
        exit_levels: usize,
        nesting: usize,
        phase: TransitionPhase,
        storage: &mut P,
        context: &mut SubmachineContext<'ctx, 'data, P>,
    ) -> impl Future<Output = ()> {
        async move {
            if exit_levels > Self::state_depth(source) {
                return;
            }

            let Some(instance) = Self::instance(storage) else {
                return;
            };

            match nesting.checked_sub(1) {
                Some(0) => {
                    Self::with_context(
                        context,
                        TransitionHook {
                            instance,
                            source,
                            target,
                            phase,
                        },
                    )
                    .await;
                }
                Some(deeper) => {
                    Self::with_context(
                        context,
                        DeeperTransitionHook {
                            instance,
                            source,
                            target,
                            exit_levels,
                            deeper,
                            phase,
                        },
                    )
                    .await;
                }
                None => {}
            }
        }
    }
}

impl<P: AwaitableParent, B: AwaitableMount<P>> AwaitableMountOps<P> for B {}

// MARK: Dispatch Operations

/// The point of a dispatch at which a dispatch hook of the child runs.
#[derive(Copy, Clone)]
enum DispatchPhase {
    /// Before the node handles the event.
    Before,
    /// After the node handled the event.
    After,
}

/// The dispatch hook of the child that `phase` selects.
///
/// The hooks and the dispatch of a node are separate operations, so the
/// context of the child is built once for each of them.
struct DispatchHook<'a, 'sub, C: AwaitableSubmachine + 'sub> {
    instance: &'a mut C,
    node: StateOrSuperstate<'a, <C as Machine>::State, SubmachineSuperstate<'sub, C>>,
    event: &'a <C as Submachine>::Event,
    phase: DispatchPhase,
}

impl<C: AwaitableSubmachine> AsyncContextOperation<C> for DispatchHook<'_, '_, C> {
    type Output = ();

    async fn run<'ctx, 'data: 'ctx>(self, context: &mut SubmachineContext<'ctx, 'data, C>) {
        match self.phase {
            DispatchPhase::Before => {
                C::before_dispatch(self.instance, self.node, self.event, context).await;
            }
            DispatchPhase::After => {
                C::after_dispatch(self.instance, self.node, self.event, context).await;
            }
        }
    }
}

/// The dispatch of an event to the child's leaf state.
struct DispatchState<'a, C: AwaitableSubmachine> {
    instance: &'a mut C,
    state: &'a mut <C as Machine>::State,
    event: <C as Submachine>::Event,
}

impl<C: AwaitableSubmachine> AsyncContextOperation<C> for DispatchState<'_, C> {
    type Output = Dispatched<C, <C as Submachine>::Event>;

    async fn run<'ctx, 'data: 'ctx>(
        self,
        context: &mut SubmachineContext<'ctx, 'data, C>,
    ) -> Self::Output {
        C::dispatch_state(self.state, self.instance, self.event, context).await
    }
}

/// The dispatch of an event to the child's superstate.
struct DispatchSuperstate<'a, 'sub, C: AwaitableSubmachine + 'sub> {
    instance: &'a mut C,
    superstate: &'a mut SubmachineSuperstate<'sub, C>,
    event: <C as Submachine>::Event,
}

impl<C: AwaitableSubmachine> AsyncContextOperation<C> for DispatchSuperstate<'_, '_, C> {
    type Output = Dispatched<C, <C as Submachine>::Event>;

    async fn run<'ctx, 'data: 'ctx>(
        self,
        context: &mut SubmachineContext<'ctx, 'data, C>,
    ) -> Self::Output {
        C::dispatch_superstate(self.superstate, self.instance, self.event, context).await
    }
}

// MARK: Action Operations

/// The entry action of the child's state.
struct EnterState<'a, C: AwaitableSubmachine> {
    instance: &'a mut C,
    state: &'a mut <C as Machine>::State,
}

impl<C: AwaitableSubmachine> AsyncContextOperation<C> for EnterState<'_, C> {
    type Output = ();

    async fn run<'ctx, 'data: 'ctx>(self, context: &mut SubmachineContext<'ctx, 'data, C>) {
        C::enter_state(self.state, self.instance, context).await;
    }
}

/// The exit action of the child's state.
struct ExitState<'a, C: AwaitableSubmachine> {
    instance: &'a mut C,
    state: &'a mut <C as Machine>::State,
}

impl<C: AwaitableSubmachine> AsyncContextOperation<C> for ExitState<'_, C> {
    type Output = ();

    async fn run<'ctx, 'data: 'ctx>(self, context: &mut SubmachineContext<'ctx, 'data, C>) {
        C::exit_state(self.state, self.instance, context).await;
    }
}

/// The entry action of the child's superstate.
struct EnterSuperstate<'a, 'sub, C: AwaitableSubmachine + 'sub> {
    instance: &'a mut C,
    superstate: &'a mut SubmachineSuperstate<'sub, C>,
}

impl<C: AwaitableSubmachine> AsyncContextOperation<C> for EnterSuperstate<'_, '_, C> {
    type Output = ();

    async fn run<'ctx, 'data: 'ctx>(self, context: &mut SubmachineContext<'ctx, 'data, C>) {
        C::enter_superstate(self.superstate, self.instance, context).await;
    }
}

/// The exit action of the child's superstate.
struct ExitSuperstate<'a, 'sub, C: AwaitableSubmachine + 'sub> {
    instance: &'a mut C,
    superstate: &'a mut SubmachineSuperstate<'sub, C>,
}

impl<C: AwaitableSubmachine> AsyncContextOperation<C> for ExitSuperstate<'_, '_, C> {
    type Output = ();

    async fn run<'ctx, 'data: 'ctx>(self, context: &mut SubmachineContext<'ctx, 'data, C>) {
        C::exit_superstate(self.superstate, self.instance, context).await;
    }
}

/// The initial effect of the child machine, which runs through its effect
/// handler.
struct MachineInitialEffect<'a, C: AwaitableSubmachine> {
    instance: &'a mut C,
}

impl<C: AwaitableSubmachine> AsyncContextOperation<C> for MachineInitialEffect<'_, C> {
    type Output = ();

    async fn run<'ctx, 'data: 'ctx>(self, context: &mut SubmachineContext<'ctx, 'data, C>) {
        C::run_initial_effect(self.instance, context).await;
    }
}

/// The initial effect of the child's superstate.
struct SuperstateInitialEffect<'a, 'sub, C: AwaitableSubmachine + 'sub> {
    instance: &'a mut C,
    superstate: &'a mut SubmachineSuperstate<'sub, C>,
}

impl<C: AwaitableSubmachine> AsyncContextOperation<C> for SuperstateInitialEffect<'_, '_, C> {
    type Output = ();

    async fn run<'ctx, 'data: 'ctx>(self, context: &mut SubmachineContext<'ctx, 'data, C>) {
        C::run_superstate_initial_effect(self.superstate, self.instance, context).await;
    }
}

// MARK: Transition Operations

/// The transition hook of the child that `phase` selects.
struct TransitionHook<'a, C: AwaitableSubmachine> {
    instance: &'a mut C,
    source: &'a <C as Machine>::State,
    target: &'a <C as Machine>::State,
    phase: TransitionPhase,
}

impl<C: AwaitableSubmachine> AsyncContextOperation<C> for TransitionHook<'_, C> {
    type Output = ();

    async fn run<'ctx, 'data: 'ctx>(self, context: &mut SubmachineContext<'ctx, 'data, C>) {
        match self.phase {
            TransitionPhase::Before => {
                C::before_transition(self.instance, self.source, self.target, context).await;
            }
            TransitionPhase::After => {
                C::after_transition(self.instance, self.source, self.target, context).await;
            }
        }
    }
}

/// The hook of the child's state that runs at one nesting level of a
/// transition that stays inside the mount.
struct DeeperTransitionHook<'a, C: AwaitableSubmachine> {
    instance: &'a mut C,
    source: &'a mut <C as Machine>::State,
    target: &'a mut <C as Machine>::State,
    exit_levels: usize,
    deeper: usize,
    phase: TransitionPhase,
}

impl<C: AwaitableSubmachine> AsyncContextOperation<C> for DeeperTransitionHook<'_, C> {
    type Output = ();

    async fn run<'ctx, 'data: 'ctx>(self, context: &mut SubmachineContext<'ctx, 'data, C>) {
        match self.phase {
            TransitionPhase::Before => {
                C::before_internal_transition(
                    self.source,
                    self.target,
                    self.exit_levels,
                    self.deeper,
                    self.instance,
                    context,
                )
                .await;
            }
            TransitionPhase::After => {
                C::after_internal_transition(
                    self.source,
                    self.target,
                    self.exit_levels,
                    self.deeper,
                    self.instance,
                    context,
                )
                .await;
            }
        }
    }
}

// MARK: Mount Lists

/// A [`MountList`] of mounts of an awaitable parent `P`.
///
/// The operations walk the sums of records of the list to the mounted machine
/// that holds a due effect and run it through the mount.
pub trait AwaitableMountList<P: AwaitableParent>: MountList<P> {
    /// Run the innermost effect of `inner` that is due at `progress`, with
    /// `progress` counting the levels of `P`, and resolve to what the step did.
    ///
    /// The effect runs on the instance of the mount whose record holds it,
    /// through the child's own runner, so that the innermost effect of the
    /// child's records runs first. A vacant instance drops the record.
    fn run_next_due_inner_exit<'ctx, 'data: 'ctx>(
        storage: &mut P,
        inner: &mut Self::InnerExits,
        progress: ExitProgress,
        context: &mut SubmachineContext<'ctx, 'data, P>,
    ) -> impl Future<Output = InnerExitStep>;

    /// Run the entry effect that `inner` carries for the level at `depth`, with
    /// `depth` counting the levels of `P`, and remove it from the record once
    /// its call completed.
    ///
    /// The effect of a mount node runs through the effect handler of the child
    /// when `depth` is the depth of the mount node, and a deeper level is
    /// handed to the child with the depth of the mount node subtracted.
    fn run_inner_entry_effect<'ctx, 'data: 'ctx>(
        storage: &mut P,
        inner: &mut Self::InnerEntries,
        depth: usize,
        context: &mut SubmachineContext<'ctx, 'data, P>,
    ) -> impl Future<Output = ()>;
}

/// The end of a mount list holds no mounted machine, so every sum of records
/// is uninhabited.
impl<P: AwaitableParent> AwaitableMountList<P> for () {
    async fn run_next_due_inner_exit<'ctx, 'data: 'ctx>(
        _storage: &mut P,
        inner: &mut Self::InnerExits,
        _progress: ExitProgress,
        _context: &mut SubmachineContext<'ctx, 'data, P>,
    ) -> InnerExitStep {
        match *inner {}
    }

    async fn run_inner_entry_effect<'ctx, 'data: 'ctx>(
        _storage: &mut P,
        inner: &mut Self::InnerEntries,
        _depth: usize,
        _context: &mut SubmachineContext<'ctx, 'data, P>,
    ) {
        match *inner {}
    }
}

impl<P: AwaitableParent, H: AwaitableMount<P>, T: AwaitableMountList<P>> AwaitableMountList<P>
    for (H, T)
{
    async fn run_next_due_inner_exit<'ctx, 'data: 'ctx>(
        storage: &mut P,
        inner: &mut Self::InnerExits,
        progress: ExitProgress,
        context: &mut SubmachineContext<'ctx, 'data, P>,
    ) -> InnerExitStep {
        match inner {
            RecordSum::Here(child_exits) => {
                let child_progress = ExitProgress {
                    active_depth: progress.active_depth.saturating_sub(H::DEPTH),
                    boundary_depth: progress.boundary_depth.saturating_sub(H::DEPTH),
                    outermost: progress.outermost,
                };

                let due = progress.active_depth >= H::DEPTH
                    && <<H::Child as Machine>::Mounts as Mounts<H::Child>>::has_due_exit(
                        child_exits,
                        child_progress,
                    );

                if !due {
                    return InnerExitStep::NotDue;
                }

                // Only user code can empty an active instance field, and the
                // effects of the absent instance are then dropped.
                let Some(instance) = H::instance(storage) else {
                    return InnerExitStep::Spent;
                };

                H::with_context(
                    context,
                    NextDueExit {
                        instance,
                        exits: &mut *child_exits,
                        progress: child_progress,
                    },
                )
                .await;

                if <<H::Child as Machine>::Mounts as Mounts<H::Child>>::is_spent(child_exits) {
                    InnerExitStep::Spent
                } else {
                    InnerExitStep::Ran
                }
            }
            RecordSum::There(tail) => {
                T::run_next_due_inner_exit(storage, tail, progress, context).await
            }
        }
    }

    async fn run_inner_entry_effect<'ctx, 'data: 'ctx>(
        storage: &mut P,
        inner: &mut Self::InnerEntries,
        depth: usize,
        context: &mut SubmachineContext<'ctx, 'data, P>,
    ) {
        match inner {
            RecordSum::Here(entry) => {
                if depth == H::DEPTH {
                    if let Some(effect) = &entry.effect {
                        if let Some(instance) = H::instance(storage) {
                            H::with_context(context, CallEffect { instance, effect }).await;
                        }

                        // The effect leaves the record only after its call
                        // completed.
                        entry.effect = None;
                    }
                } else if depth > H::DEPTH
                    && let Some(instance) = H::instance(storage)
                {
                    H::with_context(
                        context,
                        RunEntryEffect {
                            instance,
                            entries: &mut entry.inner,
                            depth: depth - H::DEPTH,
                        },
                    )
                    .await;
                }
            }
            RecordSum::There(tail) => {
                T::run_inner_entry_effect(storage, tail, depth, context).await;
            }
        }
    }
}

// MARK: Record Operations

/// The innermost due effect of the child's exit record.
struct NextDueExit<'a, C: AwaitableSubmachine> {
    instance: &'a mut C,
    exits: &'a mut <<C as Machine>::Mounts as Mounts<C>>::Exits,
    progress: ExitProgress,
}

impl<C: AwaitableSubmachine> AsyncContextOperation<C> for NextDueExit<'_, C> {
    type Output = ();

    async fn run<'ctx, 'data: 'ctx>(self, context: &mut SubmachineContext<'ctx, 'data, C>) {
        C::run_next_due_exit(self.instance, self.exits, self.progress, context).await;
    }
}

/// An effect of the child's own effect handler.
struct CallEffect<'a, C: AwaitableSubmachine> {
    instance: &'a mut C,
    effect: &'a <C as Machine>::Effect,
}

impl<C: AwaitableSubmachine> AsyncContextOperation<C> for CallEffect<'_, C> {
    type Output = ();

    async fn run<'ctx, 'data: 'ctx>(self, context: &mut SubmachineContext<'ctx, 'data, C>) {
        C::call_effect(self.instance, self.effect, context).await;
    }
}

/// The entry effect that the child's record carries for one of its levels.
struct RunEntryEffect<'a, C: AwaitableSubmachine> {
    instance: &'a mut C,
    entries: &'a mut <<C as Machine>::Mounts as Mounts<C>>::Entries,
    depth: usize,
}

impl<C: AwaitableSubmachine> AsyncContextOperation<C> for RunEntryEffect<'_, C> {
    type Output = ();

    async fn run<'ctx, 'data: 'ctx>(self, context: &mut SubmachineContext<'ctx, 'data, C>) {
        C::run_entry_effect(self.instance, self.entries, self.depth, context).await;
    }
}

// MARK: Record Runners

/// Run the innermost effect of `exits` that is due at `progress` and remove it
/// from the record once it ran.
///
/// The record of a mounted machine runs before the effect of `P` itself, and a
/// record that holds no effect any more is dropped before the effect of `P`
/// runs. The effect of a mounted machine is the outermost effect of the
/// transition exactly when no enclosing record holds an own effect. If the
/// returned future is dropped before the effect's call completed, the effect
/// stays in the record.
pub async fn await_next_due_exit<
    'ctx,
    'data: 'ctx,
    P: AwaitableParent<Mounts: AwaitableMountList<P>>,
>(
    storage: &mut P,
    exits: &mut <P::Mounts as Mounts<P>>::Exits,
    progress: ExitProgress,
    context: &mut SubmachineContext<'ctx, 'data, P>,
) {
    let inner_progress = ExitProgress {
        outermost: progress.outermost && <P::Mounts as Mounts<P>>::own_effect(exits).is_none(),
        ..progress
    };

    if let Some(inner) = <P::Mounts as MountList<P>>::inner_exits_mut(exits) {
        match <P::Mounts as AwaitableMountList<P>>::run_next_due_inner_exit(
            storage,
            inner,
            inner_progress,
            context,
        )
        .await
        {
            InnerExitStep::Spent => {
                <P::Mounts as MountList<P>>::clear_inner_exits(exits);

                return;
            }
            InnerExitStep::Ran => return,
            InnerExitStep::NotDue => {}
        }
    }

    if progress.own_effect_is_due()
        && let Some(effect) = <P::Mounts as Mounts<P>>::own_effect(exits)
    {
        // The effect leaves the record only after its call completed.
        IntoStateMachine::call_effect(storage, effect, context).await;
        <P::Mounts as Mounts<P>>::clear_own_effect(exits);
    }
}

/// Run the entry effect that `entries` carries for the level at `depth` and
/// remove it from the record once it ran.
///
/// `depth` counts the levels of `P`. If the returned future is dropped before
/// the effect's call completed, the effect stays in the record.
pub async fn await_entry_effect<
    'ctx,
    'data: 'ctx,
    P: AwaitableParent<Mounts: AwaitableMountList<P>>,
>(
    storage: &mut P,
    entries: &mut <P::Mounts as Mounts<P>>::Entries,
    depth: usize,
    context: &mut SubmachineContext<'ctx, 'data, P>,
) {
    if let Some(inner) = <P::Mounts as MountList<P>>::inner_entries_mut(entries) {
        <P::Mounts as AwaitableMountList<P>>::run_inner_entry_effect(
            storage, inner, depth, context,
        )
        .await;
    }
}

#[cfg(test)]
mod tests {
    use futures::executor::block_on;

    use super::super::fixtures::{
        Latch, LatchState, LatchSuperstate, PinState, Rack, RackEvent, RackMountSlot,
        RackMountSpare, RackState, RackSuperstate,
    };
    use crate::private::AwaitableMountOps as _;
    use crate::private::{
        Dispatched, EntryVertex, ExitProgress, MountEntry, MountExits, Mounts, NodeOutcome,
        RecordSum, TransitionKind, TransitionPhase, await_entry_effect, await_next_due_exit,
    };
    use crate::{Machine, StateTarget, SubmachineNode};

    type RackMounts = <Rack as Machine>::Mounts;

    fn held() -> LatchState {
        LatchState::Held(PinState::Idle)
    }

    fn rack_with_spare() -> Rack {
        Rack {
            spare: Some(Latch::default()),
            ..Rack::default()
        }
    }

    fn spare_trace(rack: &Rack) -> Option<&[&'static str]> {
        rack.spare.as_ref().map(Latch::recorded)
    }

    #[test]
    fn awaitable_dispatch_crossings() {
        let mut vacant = Rack::default();
        let vacant_result = block_on(RackMountSpare::dispatch_state(
            &mut held(),
            &mut vacant,
            RackEvent::Ping,
            &mut (),
        ));

        assert_eq!(
            vacant_result,
            Dispatched {
                outcome: NodeOutcome::DeferToMount { mount_offset: 2 },
                event: RackEvent::Ping,
            }
        );

        let mut filled = rack_with_spare();
        let unprojected = block_on(RackMountSpare::dispatch_state(
            &mut held(),
            &mut filled,
            RackEvent::Other,
            &mut (),
        ));

        assert_eq!(
            unprojected,
            Dispatched {
                outcome: NodeOutcome::DeferToMount { mount_offset: 2 },
                event: RackEvent::Other,
            }
        );
        assert_eq!(spare_trace(&filled), Some(&[][..]));

        let dispatched = block_on(RackMountSpare::dispatch_state(
            &mut held(),
            &mut filled,
            RackEvent::Ping,
            &mut (),
        ));

        assert_eq!(
            dispatched,
            Dispatched {
                outcome: NodeOutcome::Transition {
                    target: StateTarget::new(RackState::Slot(held())),
                    kind: TransitionKind::External,
                    handler_offset: 2,
                    exits: MountExits {
                        own: Some(64),
                        inner: Some(RecordSum::There(RecordSum::Here(MountExits {
                            own: Some(16),
                            inner: None,
                        }))),
                    },
                },
                event: RackEvent::Ping,
            }
        );
        assert_eq!(
            spare_trace(&filled),
            Some(
                &[
                    "latch before dispatch",
                    "latch dispatch",
                    "latch after dispatch"
                ][..]
            )
        );
    }

    #[test]
    fn awaitable_exit_point_super_defers() {
        let mut rack = Rack {
            slot: Some(Latch::default()),
            ..Rack::default()
        };
        let dispatched = block_on(RackMountSlot::dispatch_state(
            &mut held(),
            &mut rack,
            RackEvent::Ping,
            &mut (),
        ));

        assert_eq!(
            dispatched,
            Dispatched {
                outcome: NodeOutcome::DeferToMount { mount_offset: 2 },
                event: RackEvent::Ping,
            }
        );
    }

    #[test]
    fn awaitable_superstate_dispatch_lifts_and_defers() {
        let mut superstate = LatchSuperstate::Held(SubmachineNode::Mount);
        let mut vacant = Rack::default();
        let deferred = block_on(RackMountSlot::dispatch_superstate(
            &mut superstate,
            &mut vacant,
            RackEvent::Ping,
            &mut (),
        ));

        // The superstate is one level deep inside the child.
        assert_eq!(
            deferred,
            Dispatched {
                outcome: NodeOutcome::DeferToMount { mount_offset: 1 },
                event: RackEvent::Ping,
            }
        );

        let mut rack = Rack {
            slot: Some(Latch::default()),
            ..Rack::default()
        };
        let dispatched = block_on(RackMountSlot::dispatch_superstate(
            &mut superstate,
            &mut rack,
            RackEvent::Ping,
            &mut (),
        ));

        assert_eq!(
            dispatched,
            Dispatched {
                outcome: NodeOutcome::Super,
                event: RackEvent::Ping,
            }
        );
        assert_eq!(
            rack.slot.as_ref().map(Latch::recorded),
            Some(&["latch before dispatch", "latch after dispatch"][..])
        );
    }

    #[test]
    fn awaitable_addressing_projects() {
        let superstate = LatchSuperstate::Held(SubmachineNode::Mount);

        assert_eq!(
            RackMountSlot::state_is_addressed(&held(), RackEvent::Ping),
            (true, RackEvent::Ping)
        );
        assert_eq!(
            RackMountSlot::state_is_addressed(&held(), RackEvent::Other),
            (false, RackEvent::Other)
        );
        assert_eq!(
            RackMountSlot::superstate_is_addressed(&superstate, RackEvent::Ping),
            (true, RackEvent::Ping)
        );
        assert_eq!(
            RackMountSlot::superstate_is_addressed(&superstate, RackEvent::Other),
            (false, RackEvent::Other)
        );
    }

    #[test]
    fn awaitable_mount_node_lifecycle() {
        let mut rack = Rack::default();
        let mut node = SubmachineNode::Mount;

        block_on(RackMountSlot::enter_superstate(
            &mut node,
            &mut rack,
            &mut (),
        ));

        assert!(rack.slot.is_some());

        block_on(RackMountSlot::enter_state(&mut held(), &mut rack, &mut ()));
        block_on(RackMountSlot::exit_state(&mut held(), &mut rack, &mut ()));

        assert_eq!(
            rack.slot.as_ref().map(Latch::recorded),
            Some(&["latch enter held", "latch exit held"][..])
        );

        block_on(RackMountSlot::exit_superstate(
            &mut node,
            &mut rack,
            &mut (),
        ));

        assert!(rack.slot.is_none());

        // Without an instance the actions are skipped.
        block_on(RackMountSlot::enter_state(&mut held(), &mut rack, &mut ()));

        assert!(rack.slot.is_none());

        block_on(RackMountSlot::enter_superstate(
            &mut node,
            &mut rack,
            &mut (),
        ));
        RackMountSlot::leave_silently(&mut node, &mut rack);

        assert!(rack.slot.is_none());
        assert!(rack.spare.is_none());
    }

    #[test]
    fn awaitable_superstate_actions_run_on_the_instance() {
        let mut rack = Rack {
            slot: Some(Latch::default()),
            ..Rack::default()
        };
        let mut node = SubmachineNode::Inner(LatchSuperstate::Held(SubmachineNode::Mount));

        block_on(RackMountSlot::enter_superstate(
            &mut node,
            &mut rack,
            &mut (),
        ));
        block_on(RackMountSlot::exit_superstate(
            &mut node,
            &mut rack,
            &mut (),
        ));
        RackMountSlot::leave_silently(&mut node, &mut rack);

        // The mounted instance stays: only the mount node releases it.
        assert_eq!(
            rack.slot.as_ref().map(Latch::recorded),
            Some(
                &[
                    "latch enter held superstate",
                    "latch exit held superstate",
                    "latch leave silently"
                ][..]
            )
        );
    }

    #[test]
    fn awaitable_initial_effect_runs_for_the_mount_node_only() {
        let mut rack = Rack {
            slot: Some(Latch::default()),
            ..Rack::default()
        };
        let mut inner = SubmachineNode::Inner(LatchSuperstate::Held(SubmachineNode::Mount));

        block_on(RackMountSlot::run_initial_effect(
            &mut inner,
            &mut rack,
            &mut (),
        ));

        assert_eq!(rack.slot.as_ref().map(|latch| latch.effects), Some(0));

        block_on(RackMountSlot::run_initial_effect(
            &mut SubmachineNode::Mount,
            &mut rack,
            &mut (),
        ));

        assert_eq!(rack.slot.as_ref().map(|latch| latch.effects), Some(9));

        let mut vacant = Rack::default();

        block_on(RackMountSlot::run_initial_effect(
            &mut SubmachineNode::Mount,
            &mut vacant,
            &mut (),
        ));

        assert!(vacant.slot.is_none());
    }

    #[test]
    fn awaitable_structure_and_hooks() {
        let mut state = held();

        assert_eq!(
            RackMountSlot::state_superstate(&mut state),
            Some(RackSuperstate::Slot(SubmachineNode::Inner(
                LatchSuperstate::Held(SubmachineNode::Mount)
            )))
        );
        assert_eq!(
            RackMountSlot::superstate_parent(LatchSuperstate::Held(SubmachineNode::Mount)),
            Some(RackSuperstate::Slot(SubmachineNode::Mount))
        );
        assert_eq!(
            RackMountSlot::superstate_parent(LatchSuperstate::Nested),
            Some(RackSuperstate::Slot(SubmachineNode::Inner(
                LatchSuperstate::Held(SubmachineNode::Mount)
            )))
        );

        assert_eq!(
            RackMountSlot::internal_transition_nesting(&mut held(), &mut held(), 1),
            1
        );
        assert_eq!(
            RackMountSlot::internal_transition_nesting(&mut held(), &mut held(), 3),
            0
        );

        let mut rack = Rack {
            slot: Some(Latch::default()),
            ..Rack::default()
        };

        // A transition that exits the mount node runs no hook of the child.
        block_on(RackMountSlot::internal_transition_hook(
            &mut held(),
            &mut held(),
            3,
            1,
            TransitionPhase::Before,
            &mut rack,
            &mut (),
        ));

        assert_eq!(rack.slot.as_ref().map(Latch::recorded), Some(&[][..]));

        for phase in [TransitionPhase::Before, TransitionPhase::After] {
            block_on(RackMountSlot::internal_transition_hook(
                &mut held(),
                &mut held(),
                1,
                1,
                phase,
                &mut rack,
                &mut (),
            ));
        }

        assert_eq!(
            rack.slot.as_ref().map(Latch::recorded),
            Some(&["latch before transition", "latch after transition"][..])
        );
    }

    #[test]
    fn awaitable_structure_comparisons() {
        let mount: SubmachineNode<LatchSuperstate<'_>> = SubmachineNode::Mount;
        let inner = SubmachineNode::Inner(LatchSuperstate::Held(SubmachineNode::Mount));
        let inner_again = SubmachineNode::Inner(LatchSuperstate::Held(SubmachineNode::Mount));
        let nested = SubmachineNode::Inner(LatchSuperstate::Nested);

        assert!(RackMountSlot::same_state(&held(), &held()));
        assert!(RackMountSlot::same_superstate(
            &mount,
            &SubmachineNode::Mount
        ));
        assert!(!RackMountSlot::same_superstate(&mount, &inner));
        assert!(RackMountSlot::same_superstate(&inner, &inner_again));
        assert!(!RackMountSlot::same_superstate(&inner, &nested));
        assert_eq!(RackMountSlot::superstate_depth(&mount), 1);
        assert_eq!(RackMountSlot::superstate_depth(&inner), 2);
        assert_eq!(RackMountSlot::superstate_depth(&nested), 3);
    }

    #[test]
    fn awaitable_next_due_exit_runs_child_first() {
        let mut rack = rack_with_spare();
        let mut exits: <RackMounts as Mounts<Rack>>::Exits = MountExits {
            own: Some(32),
            inner: Some(RecordSum::There(RecordSum::Here(MountExits {
                own: Some(16),
                inner: None,
            }))),
        };

        block_on(await_next_due_exit::<Rack>(
            &mut rack,
            &mut exits,
            ExitProgress {
                active_depth: 1,
                boundary_depth: 0,
                outermost: true,
            },
            &mut (),
        ));

        assert_eq!(rack.spare.as_ref().map(|latch| latch.effects), Some(16));
        assert_eq!(rack.effects, 0);
        assert_eq!(
            exits,
            MountExits {
                own: Some(32),
                inner: None,
            }
        );

        block_on(await_next_due_exit::<Rack>(
            &mut rack,
            &mut exits,
            ExitProgress {
                active_depth: 0,
                boundary_depth: 0,
                outermost: true,
            },
            &mut (),
        ));

        assert_eq!(rack.effects, 32);
        assert_eq!(
            exits,
            MountExits {
                own: None,
                inner: None,
            }
        );
    }

    #[test]
    fn awaitable_entry_effect_runs_at_mount_level() {
        let entry = |effect| {
            Some(RecordSum::There(RecordSum::Here(MountEntry {
                effect,
                vertex: EntryVertex::Inherit,
                inner: None,
            })))
        };
        let mut rack = rack_with_spare();
        let mut entries: <RackMounts as Mounts<Rack>>::Entries = entry(Some(5));

        // The effect of the mount node waits for the level of the mount node.
        block_on(await_entry_effect::<Rack>(
            &mut rack,
            &mut entries,
            2,
            &mut (),
        ));

        assert_eq!(rack.spare.as_ref().map(|latch| latch.effects), Some(0));
        assert_eq!(entries, entry(Some(5)));

        block_on(await_entry_effect::<Rack>(
            &mut rack,
            &mut entries,
            1,
            &mut (),
        ));

        assert_eq!(rack.spare.as_ref().map(|latch| latch.effects), Some(5));
        assert_eq!(entries, entry(None));
    }
}
