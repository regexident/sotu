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

use super::{ChildExits, ExitPointHandled, ExitPointless, Mount, MountList, Route};
use crate::awaitable::IntoStateMachine;
use crate::private::{
    Awaitable, AwaitableSubmachine, ExitPointlessSubmachine, NodeOutcome, Submachine,
    SubmachineContext,
};
use crate::{Machine, Outcome};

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
