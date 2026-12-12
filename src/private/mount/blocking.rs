//! The operations of the mounts of a blocking parent.
//!
//! A blocking parent reaches a mounted machine through the boundary type of the
//! mount, which implements `BlockingMount` on top of [`Mount`]. The boundary
//! type states only what is specific to the mount: how the parent's context
//! becomes the child's, how the instance is installed, and how an exit point
//! of the child is answered. `BlockingMountOps` then provides every call
//! that crosses the boundary, so the generated code of a parent is a thin
//! match over its mount variants.
//!
//! Every call into the child's code runs as a `ContextOperation` through
//! [`BlockingMount::with_context`], which hands the operation the child's
//! context for the duration of the call alone. A call is skipped while the
//! instance field is vacant, which only user code can cause for an active
//! mount node.

use super::{ChildExits, Mount, MountList, Route};
use crate::private::{BlockingSubmachine, ExitPointlessSubmachine, NodeOutcome, SubmachineContext};
use crate::{Machine, Outcome};

// MARK: Exit Points

/// The exit point handler of a mount of a blocking parent `P`.
pub trait ExitPointHandler<P: BlockingSubmachine>: Mount<P> {
    /// Call the handler of the mount with the exit point that the mounted
    /// machine left through.
    ///
    /// The handler is skipped as if it returned [`Outcome::Super`] while the
    /// instance field is vacant, if it takes the instance as an input.
    fn call_exit_point_handler(
        storage: &mut P,
        exit_point: <Self::Child as Machine>::ExitPoint,
        context: &mut SubmachineContext<'_, '_, P>,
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
