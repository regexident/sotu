use crate::Outcome;
use crate::private::{Dispatched, NodeOutcome};

use super::IntoStateMachine;

/// A leaf state of the awaitable machine `M`.
///
/// Leaf states compare by variant only: [`State::same_state`] ignores the
/// values of any local storage a state carries. Two states with different
/// local storage therefore count as the same state when they are the same
/// variant.
///
/// A state that sits inside a superstate returns it from
/// [`State::superstate`]. Events a state does not handle are deferred to that
/// superstate by returning [`Outcome::Super`].
///
/// The handler and the actions return futures that the machine awaits before
/// it takes the next step.
pub trait State<M: IntoStateMachine>: Sized {
    /// Handle `event` and decide what the machine does next.
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut M,
        event: &M::Event,
        context: &mut M::Context<'ctx, 'data>,
    ) -> impl Future<Output = Outcome<M>>;

    /// Run when the machine enters this state.
    ///
    /// The default implementation completes immediately.
    fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut M,
        _context: &mut M::Context<'ctx, 'data>,
    ) -> impl Future<Output = ()> {
        core::future::ready(())
    }

    /// Run when the machine leaves this state.
    ///
    /// The default implementation completes immediately.
    fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut M,
        _context: &mut M::Context<'ctx, 'data>,
    ) -> impl Future<Output = ()> {
        core::future::ready(())
    }

    /// Return the superstate enclosing this state, if there is one.
    ///
    /// The superstate may borrow this state's local storage. The default
    /// implementation returns `None`.
    fn superstate(&mut self) -> Option<M::Superstate<'_>> {
        None
    }

    /// Return whether `self` and `other` are the same leaf state.
    ///
    /// The default implementation compares variants and ignores local storage
    /// values.
    fn same_state(&self, other: &Self) -> bool {
        core::mem::discriminant(self) == core::mem::discriminant(other)
    }

    /// Return whether this leaf is a final state.
    ///
    /// A final state signifies that its enclosing region is completed. Dispatch
    /// never visits a final state: events start at its superstate instead, as
    /// [`StateExt::handle`](super::StateExt::handle) describes. A hand-written
    /// machine marks a final leaf by returning `true`. The default
    /// implementation returns `false`.
    fn is_final(&self) -> bool {
        false
    }

    /// Decide the completion transition of this leaf.
    ///
    /// The machine calls this function after every initialization, restart or
    /// transition that ends with this non-final leaf active, once its entry
    /// action has completed it. The completion event belongs to this leaf
    /// alone: [`Outcome::Handled`] consumes it, while [`Outcome::Transition`]
    /// and [`Outcome::LocalTransition`] fire a completion transition that this
    /// leaf handles, after which the new configuration completes in turn. A
    /// final leaf never runs this function: its superstate completes instead,
    /// and a top-level final leaf completes the machine.
    ///
    /// The machine awaits the returned future. The default implementation
    /// returns a future that completes immediately with [`Outcome::Handled`].
    ///
    /// # Panics
    ///
    /// Returning [`Outcome::Super`] is a logic error: the machine panics in
    /// debug builds with the message ``completion function returned `Super` ``
    /// and treats it as [`Outcome::Handled`] in release builds.
    fn call_completion<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut M,
        _context: &mut M::Context<'ctx, 'data>,
    ) -> impl Future<Output = Outcome<M>> {
        core::future::ready(Outcome::Handled)
    }

    #[doc(hidden)]
    fn __is_addressed(&self, event: M::Event) -> (bool, M::Event) {
        (true, event)
    }

    #[doc(hidden)]
    fn __dispatch<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut M,
        event: M::Event,
        context: &mut M::Context<'ctx, 'data>,
    ) -> impl Future<Output = Dispatched<M, M::Event>> {
        async move {
            let outcome = self.call_handler(shared_storage, &event, context).await;

            Dispatched {
                outcome: NodeOutcome::from(outcome),
                event,
            }
        }
    }

    #[doc(hidden)]
    fn __complete<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut M,
        context: &mut M::Context<'ctx, 'data>,
    ) -> impl Future<Output = NodeOutcome<M>> {
        async move {
            let outcome = self.call_completion(shared_storage, context).await;

            NodeOutcome::from_completion(outcome)
        }
    }

    #[doc(hidden)]
    fn __internal_transition_nesting(&mut self, _target: &mut Self, _exit_levels: usize) -> usize {
        0
    }

    #[doc(hidden)]
    fn __before_internal_transition<'ctx, 'data: 'ctx>(
        &mut self,
        _target: &mut Self,
        _exit_levels: usize,
        _nesting: usize,
        _shared_storage: &mut M,
        _context: &mut M::Context<'ctx, 'data>,
    ) -> impl Future<Output = ()> {
        core::future::ready(())
    }

    #[doc(hidden)]
    fn __after_internal_transition<'ctx, 'data: 'ctx>(
        &mut self,
        _target: &mut Self,
        _exit_levels: usize,
        _nesting: usize,
        _shared_storage: &mut M,
        _context: &mut M::Context<'ctx, 'data>,
    ) -> impl Future<Output = ()> {
        core::future::ready(())
    }
}
