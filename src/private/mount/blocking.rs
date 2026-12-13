//! The operations of the mounts of a blocking parent.
//!
//! A blocking parent reaches a mounted machine through the boundary type of the
//! mount, which implements [`BlockingMount`] on top of [`Mount`]. The boundary
//! type states only what is specific to the mount: how the parent's context
//! becomes the child's, how the instance is installed, and how an exit point
//! of the child is answered. [`BlockingMountOps`] then provides every call
//! that crosses the boundary, so the generated code of a parent is a thin
//! match over its mount variants.
//!
//! Every call into the child's code runs as a [`ContextOperation`] through
//! [`BlockingMount::with_context`], which hands the operation the child's
//! context for the duration of the call alone. A call is skipped while the
//! instance field is vacant, which only user code can cause for an active
//! mount node.
//!
//! The mounts of a parent as a whole run their records through
//! [`BlockingMountList`], with [`run_next_due_exit`] and [`run_entry_effect`]
//! as the entry points that a parent's own runner methods delegate to.

use super::{ChildExits, Mount, MountList, Route};
use crate::SubmachineNode;
use crate::blocking::{IntoStateMachine, State, StateExt, Superstate, SuperstateExt};
use crate::event::SubEvent;
use crate::private::{
    BlockingSubmachine, Dispatched, ExitPointlessSubmachine, ExitProgress, Mounts, NodeOutcome,
    RecordSum, Submachine, SubmachineContext, SubmachineSuperstate, TransitionPhase,
};
use crate::{Machine, Outcome, StateOrSuperstate};

// MARK: Context Operations

/// A call into a mounted machine that needs the machine's context.
///
/// The operation holds the borrowed instance, node and inputs of the call and
/// runs once, with the context that [`BlockingMount::with_context`] builds for
/// the child.
pub trait ContextOperation<C: BlockingSubmachine> {
    /// What the call returns.
    type Output;

    /// Run the call with the context of the child `C`.
    fn run<'ctx, 'data: 'ctx>(
        self,
        context: &mut SubmachineContext<'ctx, 'data, C>,
    ) -> Self::Output;
}

// MARK: Blocking Mounts

/// A [`Mount`] of a blocking parent `P`.
pub trait BlockingMount<P: BlockingSubmachine>:
    Mount<P, Child: BlockingSubmachine> + Sized
{
    /// What happens when the mounted machine leaves through an exit point:
    /// [`ExitPointless`] for a child without exit points and
    /// [`ExitPointHandled`] for a mount with an exit point handler.
    type ExitPoints: ExitPointPolicy<P, Self>;

    /// Fill the instance field of the mount in `storage` with a new child if it
    /// is vacant, and run the entry action of the mount node.
    ///
    /// An instance that the field already holds is kept.
    fn install<'ctx, 'data: 'ctx>(storage: &mut P, context: &mut SubmachineContext<'ctx, 'data, P>);

    /// Run `operation` with the child's context, which the mount builds from
    /// the parent's `context`.
    ///
    /// The child's context is dropped when the operation returns, so its
    /// borrow of the parent's context ends before any parent code runs again.
    fn with_context<'ctx, 'data: 'ctx, O: ContextOperation<Self::Child>>(
        context: &mut SubmachineContext<'ctx, 'data, P>,
        operation: O,
    ) -> O::Output;
}

// MARK: Exit Points

/// The exit point handler of a mount of a blocking parent `P`.
pub trait ExitPointHandler<P: BlockingSubmachine>: Mount<P> {
    /// Call the handler of the mount with the exit point that the mounted
    /// machine left through.
    ///
    /// The handler is skipped as if it returned [`Outcome::Super`] while the
    /// instance field is vacant, if it takes the instance as an input.
    fn call_exit_point_handler<'ctx, 'data: 'ctx>(
        storage: &mut P,
        exit_point: <Self::Child as Machine>::ExitPoint,
        context: &mut SubmachineContext<'ctx, 'data, P>,
    ) -> Outcome<P>;
}

/// The answer of a mount of `P` to an exit point of the machine that `B`
/// mounts.
pub trait ExitPointPolicy<P: BlockingSubmachine, B: Mount<P>> {
    /// Return the outcome of the crossing of `exit_point`, which the child left
    /// through with the record `child_exits`.
    ///
    /// The visited child node lies `mount_offset` levels below the mount node.
    fn answer(
        storage: &mut P,
        exit_point: <B::Child as Machine>::ExitPoint,
        child_exits: ChildExits<B, P>,
        mount_offset: usize,
        context: &mut SubmachineContext<'_, '_, P>,
    ) -> NodeOutcome<P>
    where
        P::Mounts: MountList<P>,
        B::Position: Route<P, B, P::Mounts>;
}

/// The policy of a mount whose child has no exit point.
pub struct ExitPointless;

impl<P: BlockingSubmachine, B: Mount<P>> ExitPointPolicy<P, B> for ExitPointless
where
    B::Child: ExitPointlessSubmachine,
{
    fn answer(
        _storage: &mut P,
        exit_point: <B::Child as Machine>::ExitPoint,
        _child_exits: ChildExits<B, P>,
        _mount_offset: usize,
        _context: &mut SubmachineContext<'_, '_, P>,
    ) -> NodeOutcome<P>
    where
        P::Mounts: MountList<P>,
        B::Position: Route<P, B, P::Mounts>,
    {
        match exit_point {}
    }
}

/// The policy of a mount with an exit point handler.
///
/// A transition is handled by the mount node, a termination exits the levels
/// below the mount node first, and [`Outcome::Super`] continues at the mount
/// node, skipping the child nodes above the visited one. An exit of the parent
/// stays an exit and leaves through the next mount boundary or terminates the
/// root.
///
/// The record of the child waits for the answer. An answer with a target holds
/// it next to its own effect, while [`Outcome::Handled`] and [`Outcome::Super`]
/// decline the crossing and drop it without running its effects.
pub struct ExitPointHandled;

impl<P: BlockingSubmachine, B: ExitPointHandler<P>> ExitPointPolicy<P, B> for ExitPointHandled {
    fn answer(
        storage: &mut P,
        exit_point: <B::Child as Machine>::ExitPoint,
        child_exits: ChildExits<B, P>,
        mount_offset: usize,
        context: &mut SubmachineContext<'_, '_, P>,
    ) -> NodeOutcome<P>
    where
        P::Mounts: MountList<P>,
        B::Position: Route<P, B, P::Mounts>,
    {
        match B::call_exit_point_handler(storage, exit_point, context) {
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

// MARK: Inner Exit Steps

/// What one step of the inner record of an exit record did.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub enum InnerExitStep {
    /// No effect of a mounted machine is due.
    NotDue,
    /// An effect of a mounted machine ran, and its record still holds effects.
    Ran,
    /// The record of a mounted machine holds no effect any more, or its
    /// instance is vacant, so the parent drops the record.
    Spent,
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

/// The calls of a blocking parent across a mount boundary.
///
/// The trait is implemented for every [`BlockingMount`]. The operations that
/// lift records require the mount set of `P` to be a [`MountList`] in which the
/// mount sits at its [`Position`](Mount::Position), so that every other
/// operation stays usable for a parent that has not switched to lists yet.
pub trait BlockingMountOps<P: BlockingSubmachine>: BlockingMount<P> {
    /// Return the depth of the child's `state` inside the child.
    fn state_depth(state: &mut ChildState<Self, P>) -> usize {
        StateExt::depth(state)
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
                let (addressed, child_event) = State::__is_addressed(state, child_event);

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
                let (addressed, child_event) = Superstate::__is_addressed(superstate, child_event);

                (addressed, child_event.embed())
            }
            Err(event) => (false, event),
        }
    }

    /// Dispatch `event` to the child's `state` alone and return its outcome as
    /// seen from `P`.
    ///
    /// The child's dispatch hooks surround the state, so they nest inside the
    /// hooks of every enclosing machine. Without an instance, or when the
    /// projection of `event` fails, the remaining child nodes are skipped by
    /// deferring to the mount node, which lies as many levels above `state`
    /// as `state` is deep inside the child. An exit point of the child is
    /// answered by the policy of the mount.
    fn dispatch_state(
        state: &mut ChildState<Self, P>,
        storage: &mut P,
        event: ParentEvent<P>,
        context: &mut SubmachineContext<'_, '_, P>,
    ) -> Dispatched<P, ParentEvent<P>>
    where
        P::Mounts: MountList<P>,
        Self::Position: Route<P, Self, P::Mounts>,
    {
        let mount_offset = Self::state_depth(state);

        let Some(instance) = Self::instance(storage) else {
            return Dispatched {
                outcome: NodeOutcome::DeferToMount { mount_offset },
                event,
            };
        };

        let child_event = match <ChildEvent<Self, P> as SubEvent<ParentEvent<P>>>::project(event) {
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
        );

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
        );

        Self::with_context(
            context,
            DispatchHook {
                instance,
                node: StateOrSuperstate::State(&*state),
                event: &child_event,
                phase: DispatchPhase::After,
            },
        );

        let event = child_event.embed();

        match outcome.lift::<P, Self>() {
            Ok(outcome) => Dispatched { outcome, event },
            Err((exit_point, child_exits)) => Dispatched {
                outcome: <Self::ExitPoints as ExitPointPolicy<P, Self>>::answer(
                    storage,
                    exit_point,
                    child_exits,
                    mount_offset,
                    context,
                ),
                event,
            },
        }
    }

    /// Dispatch `event` to the child's `superstate` alone and return its
    /// outcome as seen from `P`.
    ///
    /// It follows the rules of [`dispatch_state`](BlockingMountOps::dispatch_state),
    /// with the depth of `superstate` inside the child as the distance to the
    /// mount node.
    fn dispatch_superstate<'sub>(
        superstate: &mut SubmachineSuperstate<'sub, Self::Child>,
        storage: &mut P,
        event: ParentEvent<P>,
        context: &mut SubmachineContext<'_, '_, P>,
    ) -> Dispatched<P, ParentEvent<P>>
    where
        Self::Child: 'sub,
        P::Mounts: MountList<P>,
        Self::Position: Route<P, Self, P::Mounts>,
    {
        let mount_offset = SuperstateExt::depth(superstate);

        let Some(instance) = Self::instance(storage) else {
            return Dispatched {
                outcome: NodeOutcome::DeferToMount { mount_offset },
                event,
            };
        };

        let child_event = match <ChildEvent<Self, P> as SubEvent<ParentEvent<P>>>::project(event) {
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
        );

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
        );

        Self::with_context(
            context,
            DispatchHook {
                instance,
                node: StateOrSuperstate::Superstate(&*superstate),
                event: &child_event,
                phase: DispatchPhase::After,
            },
        );

        let event = child_event.embed();

        match outcome.lift::<P, Self>() {
            Ok(outcome) => Dispatched { outcome, event },
            Err((exit_point, child_exits)) => Dispatched {
                outcome: <Self::ExitPoints as ExitPointPolicy<P, Self>>::answer(
                    storage,
                    exit_point,
                    child_exits,
                    mount_offset,
                    context,
                ),
                event,
            },
        }
    }

    /// Run the entry action of the child's `state` on the mounted instance,
    /// if there is one.
    fn enter_state(
        state: &mut ChildState<Self, P>,
        storage: &mut P,
        context: &mut SubmachineContext<'_, '_, P>,
    ) {
        if let Some(instance) = Self::instance(storage) {
            Self::with_context(context, EnterState { instance, state });
        }
    }

    /// Run the exit action of the child's `state` on the mounted instance, if
    /// there is one.
    fn exit_state(
        state: &mut ChildState<Self, P>,
        storage: &mut P,
        context: &mut SubmachineContext<'_, '_, P>,
    ) {
        if let Some(instance) = Self::instance(storage) {
            Self::with_context(context, ExitState { instance, state });
        }
    }

    /// Run the entry action of `node`.
    ///
    /// The mount node installs the instance, and a superstate of the child runs
    /// its own entry action on the mounted instance.
    fn enter_superstate<'sub>(
        node: &mut ChildNode<'sub, Self, P>,
        storage: &mut P,
        context: &mut SubmachineContext<'_, '_, P>,
    ) where
        Self::Child: 'sub,
    {
        match node {
            SubmachineNode::Mount => Self::install(storage, context),
            SubmachineNode::Inner(superstate) => {
                if let Some(instance) = Self::instance(storage) {
                    Self::with_context(
                        context,
                        EnterSuperstate {
                            instance,
                            superstate,
                        },
                    );
                }
            }
        }
    }

    /// Run the exit action of `node`.
    ///
    /// A superstate of the child runs its own exit action on the mounted
    /// instance, and the mount node releases the instance.
    fn exit_superstate<'sub>(
        node: &mut ChildNode<'sub, Self, P>,
        storage: &mut P,
        context: &mut SubmachineContext<'_, '_, P>,
    ) where
        Self::Child: 'sub,
    {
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
                    );
                }
            }
        }
    }

    /// Leave `node` without running its exit action.
    ///
    /// The mount node releases the instance, and a superstate of the child
    /// leaves silently on the mounted instance, so that the instances of nested
    /// mounts are released as well.
    fn leave_silently<'sub>(node: &mut ChildNode<'sub, Self, P>, storage: &mut P)
    where
        Self::Child: 'sub,
    {
        match node {
            SubmachineNode::Mount => Self::release(storage),
            SubmachineNode::Inner(superstate) => {
                if let Some(instance) = Self::instance(storage) {
                    Superstate::__leave_silently(superstate, instance);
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
        let node = match State::superstate(state) {
            Some(superstate) => SubmachineNode::Inner(superstate),
            None => SubmachineNode::Mount,
        };

        Some(Self::wrap_superstate(node))
    }

    /// Return whether `first` and `second` are the same leaf state of the
    /// child.
    fn same_state(first: &ChildState<Self, P>, second: &ChildState<Self, P>) -> bool {
        State::same_state(first, second)
    }

    /// Return the superstate of `P` that encloses the child's `superstate`,
    /// borrowing from it.
    ///
    /// The superstate holds the child's parent of `superstate`, or the mount
    /// node if `superstate` lies at the top level of the child. It is always
    /// `Some`, because the mount node encloses every superstate of the child.
    fn superstate_parent<'a, 'sub>(
        superstate: &'a mut SubmachineSuperstate<'sub, Self::Child>,
    ) -> Option<SubmachineSuperstate<'a, P>>
    where
        P: 'a,
        Self::Child: 'a + 'sub,
    {
        let node = match Superstate::superstate(superstate) {
            Some(parent) => SubmachineNode::Inner(parent),
            None => SubmachineNode::Mount,
        };

        Some(Self::wrap_superstate(node))
    }

    /// Consume the child's `superstate` and return the superstate of `P` that
    /// encloses it, moving the storage that `superstate` borrows into it.
    ///
    /// It is always `Some`, as for
    /// [`superstate_parent`](BlockingMountOps::superstate_parent).
    fn superstate_into_parent<'sub>(
        superstate: SubmachineSuperstate<'sub, Self::Child>,
    ) -> Option<SubmachineSuperstate<'sub, P>>
    where
        P: 'sub,
        Self::Child: 'sub,
    {
        let node = match Superstate::__into_parent(superstate) {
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
                Superstate::same_state(first, second)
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
            SubmachineNode::Inner(superstate) => Self::DEPTH + Superstate::__depth(superstate),
        }
    }

    /// Run the initial effect of `node`.
    ///
    /// Entering the mount node through its initial transition takes the initial
    /// transition of the child, and a superstate of the child takes its own.
    /// Both run through the effect handler of the child, and are skipped
    /// without an instance.
    fn run_initial_effect<'sub>(
        node: &mut ChildNode<'sub, Self, P>,
        storage: &mut P,
        context: &mut SubmachineContext<'_, '_, P>,
    ) where
        Self::Child: 'sub,
    {
        let Some(instance) = Self::instance(storage) else {
            return;
        };

        match node {
            SubmachineNode::Mount => {
                Self::with_context(context, MachineInitialEffect { instance });
            }
            SubmachineNode::Inner(superstate) => {
                Self::with_context(
                    context,
                    SuperstateInitialEffect {
                        instance,
                        superstate,
                    },
                );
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
            1 + State::__internal_transition_nesting(source, target, exit_levels)
        } else {
            0
        }
    }

    /// Run the transition hooks of the mounted instances that a transition
    /// from the child's `source` to `target` stays inside.
    ///
    /// `nesting` is the value of
    /// [`internal_transition_nesting`](BlockingMountOps::internal_transition_nesting)
    /// for the same transition. Level `1` runs the hook that `phase` selects on
    /// the instance of this mount, and each deeper level is handed to the child
    /// with one level less. Nothing runs if the transition exits the mount
    /// node, or without an instance.
    fn internal_transition_hook(
        source: &mut ChildState<Self, P>,
        target: &mut ChildState<Self, P>,
        exit_levels: usize,
        nesting: usize,
        phase: TransitionPhase,
        storage: &mut P,
        context: &mut SubmachineContext<'_, '_, P>,
    ) {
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
                );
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
                );
            }
            None => {}
        }
    }
}

impl<P: BlockingSubmachine, B: BlockingMount<P>> BlockingMountOps<P> for B {}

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
struct DispatchHook<'a, 'sub, C: BlockingSubmachine + 'sub> {
    instance: &'a mut C,
    node: StateOrSuperstate<'a, <C as Machine>::State, SubmachineSuperstate<'sub, C>>,
    event: &'a <C as Submachine>::Event,
    phase: DispatchPhase,
}

impl<C: BlockingSubmachine> ContextOperation<C> for DispatchHook<'_, '_, C> {
    type Output = ();

    fn run<'ctx, 'data: 'ctx>(self, context: &mut SubmachineContext<'ctx, 'data, C>) {
        match self.phase {
            DispatchPhase::Before => {
                self.instance
                    .before_dispatch(self.node, self.event, context);
            }
            DispatchPhase::After => {
                self.instance.after_dispatch(self.node, self.event, context);
            }
        }
    }
}

/// The dispatch of an event to the child's leaf state.
struct DispatchState<'a, C: BlockingSubmachine> {
    instance: &'a mut C,
    state: &'a mut <C as Machine>::State,
    event: <C as Submachine>::Event,
}

impl<C: BlockingSubmachine> ContextOperation<C> for DispatchState<'_, C> {
    type Output = Dispatched<C, <C as Submachine>::Event>;

    fn run<'ctx, 'data: 'ctx>(
        self,
        context: &mut SubmachineContext<'ctx, 'data, C>,
    ) -> Self::Output {
        self.state.__dispatch(self.instance, self.event, context)
    }
}

/// The dispatch of an event to the child's superstate.
struct DispatchSuperstate<'a, 'sub, C: BlockingSubmachine + 'sub> {
    instance: &'a mut C,
    superstate: &'a mut SubmachineSuperstate<'sub, C>,
    event: <C as Submachine>::Event,
}

impl<C: BlockingSubmachine> ContextOperation<C> for DispatchSuperstate<'_, '_, C> {
    type Output = Dispatched<C, <C as Submachine>::Event>;

    fn run<'ctx, 'data: 'ctx>(
        self,
        context: &mut SubmachineContext<'ctx, 'data, C>,
    ) -> Self::Output {
        self.superstate
            .__dispatch(self.instance, self.event, context)
    }
}

// MARK: Action Operations

/// The entry action of the child's state.
struct EnterState<'a, C: BlockingSubmachine> {
    instance: &'a mut C,
    state: &'a mut <C as Machine>::State,
}

impl<C: BlockingSubmachine> ContextOperation<C> for EnterState<'_, C> {
    type Output = ();

    fn run<'ctx, 'data: 'ctx>(self, context: &mut SubmachineContext<'ctx, 'data, C>) {
        self.state.call_entry_action(self.instance, context);
    }
}

/// The exit action of the child's state.
struct ExitState<'a, C: BlockingSubmachine> {
    instance: &'a mut C,
    state: &'a mut <C as Machine>::State,
}

impl<C: BlockingSubmachine> ContextOperation<C> for ExitState<'_, C> {
    type Output = ();

    fn run<'ctx, 'data: 'ctx>(self, context: &mut SubmachineContext<'ctx, 'data, C>) {
        self.state.call_exit_action(self.instance, context);
    }
}

/// The entry action of the child's superstate.
struct EnterSuperstate<'a, 'sub, C: BlockingSubmachine + 'sub> {
    instance: &'a mut C,
    superstate: &'a mut SubmachineSuperstate<'sub, C>,
}

impl<C: BlockingSubmachine> ContextOperation<C> for EnterSuperstate<'_, '_, C> {
    type Output = ();

    fn run<'ctx, 'data: 'ctx>(self, context: &mut SubmachineContext<'ctx, 'data, C>) {
        self.superstate.call_entry_action(self.instance, context);
    }
}

/// The exit action of the child's superstate.
struct ExitSuperstate<'a, 'sub, C: BlockingSubmachine + 'sub> {
    instance: &'a mut C,
    superstate: &'a mut SubmachineSuperstate<'sub, C>,
}

impl<C: BlockingSubmachine> ContextOperation<C> for ExitSuperstate<'_, '_, C> {
    type Output = ();

    fn run<'ctx, 'data: 'ctx>(self, context: &mut SubmachineContext<'ctx, 'data, C>) {
        self.superstate.call_exit_action(self.instance, context);
    }
}

/// The initial effect of the child machine, which runs through its effect
/// handler.
struct MachineInitialEffect<'a, C: BlockingSubmachine> {
    instance: &'a mut C,
}

impl<C: BlockingSubmachine> ContextOperation<C> for MachineInitialEffect<'_, C> {
    type Output = ();

    fn run<'ctx, 'data: 'ctx>(self, context: &mut SubmachineContext<'ctx, 'data, C>) {
        if let Some(effect) = <C as Machine>::initial_effect() {
            self.instance.call_effect(&effect, context);
        }
    }
}

/// The initial effect of the child's superstate.
struct SuperstateInitialEffect<'a, 'sub, C: BlockingSubmachine + 'sub> {
    instance: &'a mut C,
    superstate: &'a mut SubmachineSuperstate<'sub, C>,
}

impl<C: BlockingSubmachine> ContextOperation<C> for SuperstateInitialEffect<'_, '_, C> {
    type Output = ();

    fn run<'ctx, 'data: 'ctx>(self, context: &mut SubmachineContext<'ctx, 'data, C>) {
        self.superstate.__run_initial_effect(self.instance, context);
    }
}

// MARK: Transition Operations

/// The transition hook of the child that `phase` selects.
struct TransitionHook<'a, C: BlockingSubmachine> {
    instance: &'a mut C,
    source: &'a <C as Machine>::State,
    target: &'a <C as Machine>::State,
    phase: TransitionPhase,
}

impl<C: BlockingSubmachine> ContextOperation<C> for TransitionHook<'_, C> {
    type Output = ();

    fn run<'ctx, 'data: 'ctx>(self, context: &mut SubmachineContext<'ctx, 'data, C>) {
        match self.phase {
            TransitionPhase::Before => {
                self.instance
                    .before_transition(self.source, self.target, context);
            }
            TransitionPhase::After => {
                self.instance
                    .after_transition(self.source, self.target, context);
            }
        }
    }
}

/// The hook of the child's state that runs at one nesting level of a
/// transition that stays inside the mount.
struct DeeperTransitionHook<'a, C: BlockingSubmachine> {
    instance: &'a mut C,
    source: &'a mut <C as Machine>::State,
    target: &'a mut <C as Machine>::State,
    exit_levels: usize,
    deeper: usize,
    phase: TransitionPhase,
}

impl<C: BlockingSubmachine> ContextOperation<C> for DeeperTransitionHook<'_, C> {
    type Output = ();

    fn run<'ctx, 'data: 'ctx>(self, context: &mut SubmachineContext<'ctx, 'data, C>) {
        self.source.__internal_transition_hook(
            self.target,
            self.exit_levels,
            self.deeper,
            self.phase,
            self.instance,
            context,
        );
    }
}

// MARK: Mount Lists

/// A [`MountList`] of mounts of a blocking parent `P`.
///
/// The operations walk the sums of records of the list to the mounted machine
/// that holds a due effect and run it through the mount.
pub trait BlockingMountList<P: BlockingSubmachine>: MountList<P> {
    /// Run the innermost effect of `inner` that is due at `progress`, with
    /// `progress` counting the levels of `P`.
    ///
    /// The effect runs on the instance of the mount whose record holds it,
    /// through the child's own runner, so that the innermost effect of the
    /// child's records runs first. A vacant instance drops the record.
    fn run_next_due_inner_exit(
        storage: &mut P,
        inner: &mut Self::InnerExits,
        progress: ExitProgress,
        context: &mut SubmachineContext<'_, '_, P>,
    ) -> InnerExitStep;

    /// Run the entry effect that `inner` carries for the level at `depth`, with
    /// `depth` counting the levels of `P`, and remove it from the record once
    /// it ran.
    ///
    /// The effect of a mount node runs through the effect handler of the child
    /// when `depth` is the depth of the mount node, and a deeper level is
    /// handed to the child with the depth of the mount node subtracted.
    fn run_inner_entry_effect(
        storage: &mut P,
        inner: &mut Self::InnerEntries,
        depth: usize,
        context: &mut SubmachineContext<'_, '_, P>,
    );
}

/// The end of a mount list holds no mounted machine, so every sum of records
/// is uninhabited.
impl<P: BlockingSubmachine> BlockingMountList<P> for () {
    fn run_next_due_inner_exit(
        _storage: &mut P,
        inner: &mut Self::InnerExits,
        _progress: ExitProgress,
        _context: &mut SubmachineContext<'_, '_, P>,
    ) -> InnerExitStep {
        match *inner {}
    }

    fn run_inner_entry_effect(
        _storage: &mut P,
        inner: &mut Self::InnerEntries,
        _depth: usize,
        _context: &mut SubmachineContext<'_, '_, P>,
    ) {
        match *inner {}
    }
}

impl<P: BlockingSubmachine, H: BlockingMount<P>, T: BlockingMountList<P>> BlockingMountList<P>
    for (H, T)
{
    fn run_next_due_inner_exit(
        storage: &mut P,
        inner: &mut Self::InnerExits,
        progress: ExitProgress,
        context: &mut SubmachineContext<'_, '_, P>,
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
                );

                if <<H::Child as Machine>::Mounts as Mounts<H::Child>>::is_spent(child_exits) {
                    InnerExitStep::Spent
                } else {
                    InnerExitStep::Ran
                }
            }
            RecordSum::There(tail) => T::run_next_due_inner_exit(storage, tail, progress, context),
        }
    }

    fn run_inner_entry_effect(
        storage: &mut P,
        inner: &mut Self::InnerEntries,
        depth: usize,
        context: &mut SubmachineContext<'_, '_, P>,
    ) {
        match inner {
            RecordSum::Here(entry) => {
                if depth == H::DEPTH {
                    if let Some(effect) = &entry.effect {
                        if let Some(instance) = H::instance(storage) {
                            H::with_context(context, CallEffect { instance, effect });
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
                    );
                }
            }
            RecordSum::There(tail) => T::run_inner_entry_effect(storage, tail, depth, context),
        }
    }
}

// MARK: Record Operations

/// The innermost due effect of the child's exit record.
struct NextDueExit<'a, C: BlockingSubmachine> {
    instance: &'a mut C,
    exits: &'a mut <<C as Machine>::Mounts as Mounts<C>>::Exits,
    progress: ExitProgress,
}

impl<C: BlockingSubmachine> ContextOperation<C> for NextDueExit<'_, C> {
    type Output = ();

    fn run<'ctx, 'data: 'ctx>(self, context: &mut SubmachineContext<'ctx, 'data, C>) {
        self.instance
            .__run_next_due_exit(self.exits, self.progress, context);
    }
}

/// An effect of the child's own effect handler.
struct CallEffect<'a, C: BlockingSubmachine> {
    instance: &'a mut C,
    effect: &'a <C as Machine>::Effect,
}

impl<C: BlockingSubmachine> ContextOperation<C> for CallEffect<'_, C> {
    type Output = ();

    fn run<'ctx, 'data: 'ctx>(self, context: &mut SubmachineContext<'ctx, 'data, C>) {
        self.instance.call_effect(self.effect, context);
    }
}

/// The entry effect that the child's record carries for one of its levels.
struct RunEntryEffect<'a, C: BlockingSubmachine> {
    instance: &'a mut C,
    entries: &'a mut <<C as Machine>::Mounts as Mounts<C>>::Entries,
    depth: usize,
}

impl<C: BlockingSubmachine> ContextOperation<C> for RunEntryEffect<'_, C> {
    type Output = ();

    fn run<'ctx, 'data: 'ctx>(self, context: &mut SubmachineContext<'ctx, 'data, C>) {
        self.instance
            .__run_entry_effect(self.entries, self.depth, context);
    }
}

// MARK: Record Runners

/// Run the innermost effect of `exits` that is due at `progress` and remove it
/// from the record once it ran.
///
/// The record of a mounted machine runs before the effect of `P` itself, and a
/// record that holds no effect any more is dropped before the effect of `P`
/// runs. The effect of a mounted machine is the outermost effect of the
/// transition exactly when no enclosing record holds an own effect.
pub fn run_next_due_exit<P: BlockingSubmachine<Mounts: BlockingMountList<P>>>(
    storage: &mut P,
    exits: &mut <P::Mounts as Mounts<P>>::Exits,
    progress: ExitProgress,
    context: &mut SubmachineContext<'_, '_, P>,
) {
    let inner_progress = ExitProgress {
        outermost: progress.outermost && <P::Mounts as Mounts<P>>::own_effect(exits).is_none(),
        ..progress
    };

    if let Some(inner) = <P::Mounts as MountList<P>>::inner_exits_mut(exits) {
        match <P::Mounts as BlockingMountList<P>>::run_next_due_inner_exit(
            storage,
            inner,
            inner_progress,
            context,
        ) {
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
        IntoStateMachine::call_effect(storage, effect, context);
        <P::Mounts as Mounts<P>>::clear_own_effect(exits);
    }
}

/// Run the entry effect that `entries` carries for the level at `depth` and
/// remove it from the record once it ran.
///
/// `depth` counts the levels of `P`.
pub fn run_entry_effect<P: BlockingSubmachine<Mounts: BlockingMountList<P>>>(
    storage: &mut P,
    entries: &mut <P::Mounts as Mounts<P>>::Entries,
    depth: usize,
    context: &mut SubmachineContext<'_, '_, P>,
) {
    if let Some(inner) = <P::Mounts as MountList<P>>::inner_entries_mut(entries) {
        <P::Mounts as BlockingMountList<P>>::run_inner_entry_effect(storage, inner, depth, context);
    }
}

#[cfg(test)]
mod tests {
    use super::super::fixtures::{
        Frame, FrameEvent, FrameMountLeft, FrameMountRight, FrameState, FrameSuperstate, Latch,
        LatchState, LatchSuperstate, PinState,
    };
    use crate::private::BlockingMountOps as _;
    use crate::private::{
        BlockingMountList, Dispatched, EntryVertex, ExitProgress, InnerExitStep, MountEntry,
        MountExits, MountList, Mounts, NodeOutcome, RecordSum, TransitionKind, TransitionPhase,
        run_entry_effect, run_next_due_exit,
    };
    use crate::{Machine, StateTarget, SubmachineNode};

    type FrameMounts = <Frame as Machine>::Mounts;

    fn held() -> LatchState {
        LatchState::Held(PinState::Idle)
    }

    fn frame_with_right() -> Frame {
        Frame {
            right: Some(Latch::default()),
            ..Frame::default()
        }
    }

    fn right_trace(frame: &Frame) -> Option<&[&'static str]> {
        frame.right.as_ref().map(Latch::recorded)
    }

    #[test]
    fn state_addressing_projects() {
        assert_eq!(
            FrameMountRight::state_is_addressed(&held(), FrameEvent::Ping),
            (true, FrameEvent::Ping)
        );
        assert_eq!(
            FrameMountRight::state_is_addressed(&held(), FrameEvent::Other),
            (false, FrameEvent::Other)
        );
    }

    #[test]
    fn superstate_addressing_projects() {
        let superstate = LatchSuperstate::Held(SubmachineNode::Mount);

        assert_eq!(
            FrameMountRight::superstate_is_addressed(&superstate, FrameEvent::Ping),
            (true, FrameEvent::Ping)
        );
        assert_eq!(
            FrameMountRight::superstate_is_addressed(&superstate, FrameEvent::Other),
            (false, FrameEvent::Other)
        );
    }

    #[test]
    fn dispatch_defers_without_instance_or_projection() {
        let mut vacant = Frame::default();
        let vacant_result =
            FrameMountRight::dispatch_state(&mut held(), &mut vacant, FrameEvent::Ping, &mut ());

        assert_eq!(
            vacant_result,
            Dispatched {
                outcome: NodeOutcome::DeferToMount { mount_offset: 2 },
                event: FrameEvent::Ping,
            }
        );

        // The offset is the depth of the state inside the child, which is not
        // the depth of the mount node.
        let left_result =
            FrameMountLeft::dispatch_state(&mut held(), &mut vacant, FrameEvent::Ping, &mut ());

        assert_eq!(
            left_result,
            Dispatched {
                outcome: NodeOutcome::DeferToMount { mount_offset: 2 },
                event: FrameEvent::Ping,
            }
        );

        let mut filled = frame_with_right();
        let unprojected =
            FrameMountRight::dispatch_state(&mut held(), &mut filled, FrameEvent::Other, &mut ());

        assert_eq!(
            unprojected,
            Dispatched {
                outcome: NodeOutcome::DeferToMount { mount_offset: 2 },
                event: FrameEvent::Other,
            }
        );
        assert_eq!(right_trace(&filled), Some(&[][..]));
    }

    #[test]
    fn exit_point_answer_wraps_child_exits() {
        let mut frame = frame_with_right();
        let dispatched =
            FrameMountRight::dispatch_state(&mut held(), &mut frame, FrameEvent::Ping, &mut ());

        assert_eq!(
            dispatched,
            Dispatched {
                outcome: NodeOutcome::Transition {
                    target: StateTarget::new(FrameState::Left(held())),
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
                event: FrameEvent::Ping,
            }
        );
        assert_eq!(
            right_trace(&frame),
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
    fn exit_point_super_defers() {
        let mut frame = Frame {
            left: Some(Latch::default()),
            ..Frame::default()
        };
        let dispatched =
            FrameMountLeft::dispatch_state(&mut held(), &mut frame, FrameEvent::Ping, &mut ());

        assert_eq!(
            dispatched,
            Dispatched {
                outcome: NodeOutcome::DeferToMount { mount_offset: 2 },
                event: FrameEvent::Ping,
            }
        );
    }

    #[test]
    fn superstate_dispatch_lifts_and_defers() {
        let mut superstate = LatchSuperstate::Held(SubmachineNode::Mount);
        let mut vacant = Frame::default();
        let deferred = FrameMountRight::dispatch_superstate(
            &mut superstate,
            &mut vacant,
            FrameEvent::Ping,
            &mut (),
        );

        // The superstate is one level deep inside the child.
        assert_eq!(
            deferred,
            Dispatched {
                outcome: NodeOutcome::DeferToMount { mount_offset: 1 },
                event: FrameEvent::Ping,
            }
        );

        let mut frame = frame_with_right();
        let dispatched = FrameMountRight::dispatch_superstate(
            &mut superstate,
            &mut frame,
            FrameEvent::Ping,
            &mut (),
        );

        assert_eq!(
            dispatched,
            Dispatched {
                outcome: NodeOutcome::Super,
                event: FrameEvent::Ping,
            }
        );
        assert_eq!(
            right_trace(&frame),
            Some(&["latch before dispatch", "latch after dispatch"][..])
        );
    }

    #[test]
    fn state_actions_run_on_the_instance() {
        let mut frame = frame_with_right();

        FrameMountRight::enter_state(&mut held(), &mut frame, &mut ());
        FrameMountRight::exit_state(&mut held(), &mut frame, &mut ());

        assert_eq!(
            right_trace(&frame),
            Some(&["latch enter held", "latch exit held"][..])
        );

        // Without an instance the actions are skipped.
        let mut vacant = Frame::default();

        FrameMountRight::enter_state(&mut held(), &mut vacant, &mut ());
        FrameMountRight::exit_state(&mut held(), &mut vacant, &mut ());

        assert_eq!(right_trace(&vacant), None);
    }

    #[test]
    fn mount_node_installs_and_releases() {
        let mut frame = Frame::default();
        let mut node = SubmachineNode::Mount;

        FrameMountRight::enter_superstate(&mut node, &mut frame, &mut ());

        assert!(frame.right.is_some());

        FrameMountRight::exit_superstate(&mut node, &mut frame, &mut ());

        assert!(frame.right.is_none());

        FrameMountRight::enter_superstate(&mut node, &mut frame, &mut ());
        FrameMountRight::leave_silently(&mut node, &mut frame);

        assert!(frame.right.is_none());
        assert!(frame.left.is_none());
    }

    #[test]
    fn mount_node_entry_keeps_an_existing_instance() {
        let mut frame = Frame {
            right: Some(Latch {
                effects: 3,
                ..Latch::default()
            }),
            ..Frame::default()
        };

        FrameMountRight::enter_superstate(&mut SubmachineNode::Mount, &mut frame, &mut ());

        assert_eq!(frame.right.as_ref().map(|latch| latch.effects), Some(3));
    }

    #[test]
    fn superstate_actions_run_on_the_instance() {
        let mut frame = frame_with_right();
        let mut node = SubmachineNode::Inner(LatchSuperstate::Held(SubmachineNode::Mount));

        FrameMountRight::enter_superstate(&mut node, &mut frame, &mut ());
        FrameMountRight::exit_superstate(&mut node, &mut frame, &mut ());

        // The mounted instance stays: only the mount node releases it.
        assert_eq!(
            right_trace(&frame),
            Some(&["latch enter held superstate", "latch exit held superstate"][..])
        );

        // Without an instance the actions are skipped.
        let mut vacant = Frame::default();

        FrameMountRight::enter_superstate(&mut node, &mut vacant, &mut ());
        FrameMountRight::exit_superstate(&mut node, &mut vacant, &mut ());

        assert_eq!(right_trace(&vacant), None);
    }

    #[test]
    fn leaving_a_superstate_silently_reaches_the_instance() {
        let mut frame = frame_with_right();
        let mut node = SubmachineNode::Inner(LatchSuperstate::Held(SubmachineNode::Mount));

        FrameMountRight::leave_silently(&mut node, &mut frame);

        assert_eq!(right_trace(&frame), Some(&["latch leave silently"][..]));

        let mut vacant = Frame::default();

        FrameMountRight::leave_silently(&mut node, &mut vacant);

        assert_eq!(right_trace(&vacant), None);
    }

    #[test]
    fn superstate_structure() {
        let mut state = held();

        assert_eq!(
            FrameMountRight::state_superstate(&mut state),
            Some(FrameSuperstate::Right(SubmachineNode::Inner(
                LatchSuperstate::Held(SubmachineNode::Mount)
            )))
        );

        let mount: SubmachineNode<LatchSuperstate<'_>> = SubmachineNode::Mount;
        let inner = SubmachineNode::Inner(LatchSuperstate::Held(SubmachineNode::Mount));

        assert!(FrameMountRight::same_superstate(
            &mount,
            &SubmachineNode::Mount
        ));
        assert!(!FrameMountRight::same_superstate(&mount, &inner));
        assert_eq!(FrameMountRight::superstate_depth(&mount), 2);

        // The child's own depth of `Held` is 1 and of `Nested` is 2.
        assert_eq!(FrameMountRight::superstate_depth(&inner), 3);
        assert_eq!(
            FrameMountRight::superstate_depth(&SubmachineNode::Inner(LatchSuperstate::Nested)),
            4
        );

        let inner_again = SubmachineNode::Inner(LatchSuperstate::Held(SubmachineNode::Mount));
        let nested = SubmachineNode::Inner(LatchSuperstate::Nested);

        assert!(FrameMountRight::same_superstate(&inner, &inner_again));
        assert!(!FrameMountRight::same_superstate(&inner, &nested));
        assert!(!FrameMountRight::same_superstate(&inner, &mount));
    }

    #[test]
    fn superstate_parents_end_at_the_mount_node() {
        let mut superstate = LatchSuperstate::Held(SubmachineNode::Mount);

        assert_eq!(
            FrameMountRight::superstate_parent(&mut superstate),
            Some(FrameSuperstate::Right(SubmachineNode::Mount))
        );
        assert_eq!(
            FrameMountRight::superstate_into_parent(superstate),
            Some(FrameSuperstate::Right(SubmachineNode::Mount))
        );
    }

    #[test]
    fn nested_superstate_parents_stay_inside_the_child() {
        let mut nested = LatchSuperstate::Nested;

        assert_eq!(
            FrameMountRight::superstate_parent(&mut nested),
            Some(FrameSuperstate::Right(SubmachineNode::Inner(
                LatchSuperstate::Held(SubmachineNode::Mount)
            )))
        );
        assert_eq!(
            FrameMountRight::superstate_into_parent(nested),
            Some(FrameSuperstate::Right(SubmachineNode::Inner(
                LatchSuperstate::Held(SubmachineNode::Mount)
            )))
        );
    }

    #[test]
    fn initial_effect_runs_for_the_mount_node_only() {
        let mut frame = frame_with_right();
        let mut inner = SubmachineNode::Inner(LatchSuperstate::Held(SubmachineNode::Mount));

        FrameMountRight::run_initial_effect(&mut inner, &mut frame, &mut ());

        assert_eq!(frame.right.as_ref().map(|latch| latch.effects), Some(0));

        FrameMountRight::run_initial_effect(&mut SubmachineNode::Mount, &mut frame, &mut ());

        assert_eq!(frame.right.as_ref().map(|latch| latch.effects), Some(9));

        let mut vacant = Frame::default();

        FrameMountRight::run_initial_effect(&mut SubmachineNode::Mount, &mut vacant, &mut ());

        assert!(vacant.right.is_none());
    }

    #[test]
    fn inner_exit_step_follows_the_child_record() {
        type Inner = <FrameMounts as MountList<Frame>>::InnerExits;

        let run = |frame: &mut Frame, inner: &mut Inner, active_depth| {
            <FrameMounts as BlockingMountList<Frame>>::run_next_due_inner_exit(
                frame,
                inner,
                ExitProgress {
                    active_depth,
                    boundary_depth: 0,
                    outermost: false,
                },
                &mut (),
            )
        };
        let right =
            |own, inner| -> Inner { RecordSum::There(RecordSum::Here(MountExits { own, inner })) };

        // Nothing is due while the mount node is not active.
        let mut frame = frame_with_right();
        let mut inner = right(Some(16), None);

        assert_eq!(run(&mut frame, &mut inner, 1), InnerExitStep::NotDue);
        assert_eq!(frame.right.as_ref().map(|latch| latch.effects), Some(0));
        assert_eq!(inner, right(Some(16), None));

        // The effect of the child runs, and its record holds nothing more.
        assert_eq!(run(&mut frame, &mut inner, 2), InnerExitStep::Spent);
        assert_eq!(frame.right.as_ref().map(|latch| latch.effects), Some(16));
        assert_eq!(inner, right(None, None));

        // The record of the grandchild still holds an effect.
        let mut frame = frame_with_right();
        let mut inner = right(Some(16), Some(RecordSum::Here(Some(8))));

        assert_eq!(run(&mut frame, &mut inner, 2), InnerExitStep::Ran);
        assert_eq!(frame.right.as_ref().map(|latch| latch.effects), Some(16));
        assert_eq!(inner, right(None, Some(RecordSum::Here(Some(8)))));

        // Without an instance the record is dropped without running anything.
        let mut vacant = Frame::default();
        let mut inner = right(Some(16), None);

        assert_eq!(run(&mut vacant, &mut inner, 2), InnerExitStep::Spent);
        assert!(vacant.right.is_none());
    }

    #[test]
    fn next_due_exit_runs_child_then_own() {
        let mut frame = frame_with_right();
        let mut exits: <FrameMounts as Mounts<Frame>>::Exits = MountExits {
            own: Some(32),
            inner: Some(RecordSum::There(RecordSum::Here(MountExits {
                own: Some(16),
                inner: None,
            }))),
        };

        run_next_due_exit::<Frame>(
            &mut frame,
            &mut exits,
            ExitProgress {
                active_depth: 2,
                boundary_depth: 0,
                outermost: true,
            },
            &mut (),
        );

        assert_eq!(frame.right.as_ref().map(|latch| latch.effects), Some(16));
        assert_eq!(frame.effects, 0);
        assert_eq!(
            exits,
            MountExits {
                own: Some(32),
                inner: None,
            }
        );

        run_next_due_exit::<Frame>(
            &mut frame,
            &mut exits,
            ExitProgress {
                active_depth: 0,
                boundary_depth: 0,
                outermost: true,
            },
            &mut (),
        );

        assert_eq!(frame.effects, 32);
        assert_eq!(
            exits,
            MountExits {
                own: None,
                inner: None,
            }
        );
    }

    #[test]
    fn next_due_exit_prefers_the_child_when_both_are_due() {
        let mut frame = frame_with_right();
        let mut exits: <FrameMounts as Mounts<Frame>>::Exits = MountExits {
            own: Some(32),
            inner: Some(RecordSum::There(RecordSum::Here(MountExits {
                own: Some(16),
                inner: None,
            }))),
        };
        let progress = ExitProgress {
            active_depth: 2,
            boundary_depth: 2,
            outermost: true,
        };

        // The effect of the mount node is outermost and due, and the effect of
        // the child is due too: the child runs first.
        run_next_due_exit::<Frame>(&mut frame, &mut exits, progress, &mut ());

        assert_eq!(frame.right.as_ref().map(|latch| latch.effects), Some(16));
        assert_eq!(frame.effects, 0);

        run_next_due_exit::<Frame>(&mut frame, &mut exits, progress, &mut ());

        assert_eq!(frame.effects, 32);
    }

    #[test]
    fn entry_effect_runs_at_mount_level() {
        let entry = |effect| {
            Some(RecordSum::There(RecordSum::Here(MountEntry {
                effect,
                vertex: EntryVertex::Inherit,
                inner: None,
            })))
        };
        let mut frame = frame_with_right();
        let mut entries: <FrameMounts as Mounts<Frame>>::Entries = entry(Some(5));

        // The effect of the mount node waits for the level of the mount node.
        run_entry_effect::<Frame>(&mut frame, &mut entries, 1, &mut ());
        run_entry_effect::<Frame>(&mut frame, &mut entries, 3, &mut ());

        assert_eq!(frame.right.as_ref().map(|latch| latch.effects), Some(0));
        assert_eq!(entries, entry(Some(5)));

        run_entry_effect::<Frame>(&mut frame, &mut entries, 2, &mut ());

        assert_eq!(frame.right.as_ref().map(|latch| latch.effects), Some(5));
        assert_eq!(entries, entry(None));
    }

    #[test]
    fn internal_transition_hook_runs_child_hooks() {
        assert_eq!(
            FrameMountRight::internal_transition_nesting(&mut held(), &mut held(), 1),
            1
        );
        assert_eq!(
            FrameMountRight::internal_transition_nesting(&mut held(), &mut held(), 3),
            0
        );

        let mut frame = frame_with_right();
        let hook = |frame: &mut Frame, exit_levels, phase| {
            FrameMountRight::internal_transition_hook(
                &mut held(),
                &mut held(),
                exit_levels,
                1,
                phase,
                frame,
                &mut (),
            );
        };

        // A transition that exits the mount node runs no hook of the child.
        hook(&mut frame, 3, TransitionPhase::Before);

        assert_eq!(right_trace(&frame), Some(&[][..]));

        hook(&mut frame, 1, TransitionPhase::Before);
        hook(&mut frame, 1, TransitionPhase::After);

        assert_eq!(
            right_trace(&frame),
            Some(&["latch before transition", "latch after transition"][..])
        );
    }
}
