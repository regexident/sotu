use crate::Outcome;
use crate::private::{Dispatched, Mounts, NodeOutcome};

use super::IntoStateMachine;

/// A superstate of the machine `M`.
///
/// A superstate groups leaf states and other superstates. It handles the
/// events its members defer to it by returning [`Outcome::Super`], and it runs
/// its entry and exit actions when a transition crosses its boundary.
///
/// Superstates are created from the active leaf state through
/// [`State::superstate`](super::State::superstate) and may borrow that leaf's
/// local storage, so comparing two of them with [`Superstate::same_state`]
/// has to work across two independent lifetimes.
///
/// The unit type is a superstate that defers every event and matches only
/// itself, for hierarchies that need a placeholder at the top.
pub trait Superstate<M: IntoStateMachine> {
    /// Handle `event` and decide what the machine does next.
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut M,
        event: &M::Event,
        context: &mut M::Context<'ctx, 'data>,
    ) -> Outcome<M>;

    /// Run when the machine enters this superstate.
    fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut M,
        _context: &mut M::Context<'ctx, 'data>,
    ) {
    }

    /// Run when the machine leaves this superstate.
    fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut M,
        _context: &mut M::Context<'ctx, 'data>,
    ) {
    }

    /// Return the superstate enclosing this one, if there is one.
    ///
    /// The default implementation returns `None`.
    fn superstate(&mut self) -> Option<M::Superstate<'_>>
    where
        Self: Sized,
    {
        None
    }

    /// Return whether `self` and `other` are the same superstate.
    ///
    /// `other` may borrow from a different lifetime than `self`, which is why
    /// the method takes it through [`IntoStateMachine::Superstate`] instead of
    /// `Self`.
    fn same_state(&self, other: &M::Superstate<'_>) -> bool;

    /// Return the depth of this superstate, counting itself, as the length of
    /// its declared chain of enclosing nodes.
    #[doc(hidden)]
    fn __depth(&self) -> usize {
        0
    }

    /// Consume this superstate and return the superstate enclosing it, moving
    /// the storage it borrows into the parent.
    #[doc(hidden)]
    fn __into_parent(self) -> Option<Self>
    where
        Self: Sized,
    {
        None
    }

    /// Decide the completion transition of this superstate.
    ///
    /// The machine calls this function after every initialization, restart or
    /// transition that ends at a final state directly inside this superstate.
    /// The completion event belongs to this superstate alone:
    /// [`Outcome::Handled`] consumes it, while [`Outcome::Transition`] and
    /// [`Outcome::LocalTransition`] fire a completion transition that this
    /// superstate handles, after which the new configuration completes in
    /// turn.
    ///
    /// The default implementation returns [`Outcome::Handled`].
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
    ) -> Outcome<M> {
        Outcome::Handled
    }

    #[doc(hidden)]
    fn __is_addressed(&self, event: M::Event) -> (bool, M::Event) {
        (true, event)
    }

    #[doc(hidden)]
    fn __complete<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut M,
        context: &mut M::Context<'ctx, 'data>,
    ) -> NodeOutcome<M> {
        NodeOutcome::from_completion(self.call_completion(shared_storage, context))
    }

    /// Leave this node without running its exit action.
    ///
    /// Releases the instance of a mount node and does nothing for every other
    /// node.
    #[doc(hidden)]
    fn __leave_silently(&mut self, _shared_storage: &mut M) {}

    #[doc(hidden)]
    fn __dispatch<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut M,
        event: M::Event,
        context: &mut M::Context<'ctx, 'data>,
    ) -> Dispatched<M, M::Event> {
        let outcome = self.call_handler(shared_storage, &event, context);

        Dispatched {
            outcome: NodeOutcome::from(outcome),
            event,
        }
    }

    /// Return the effect of the initial transition of this superstate, or
    /// `None` if the transition has no effect.
    ///
    /// The machine runs the effect through
    /// [`call_effect`](IntoStateMachine::call_effect), right after the entry
    /// action of this superstate and before the entry action of the level
    /// below. It does so when it enters both levels and this superstate is the
    /// vertex that the target names, or lies below that vertex on the way to
    /// the leaf. A superstate above the target vertex is entered explicitly and
    /// runs no initial effect, and neither does any superstate when the machine
    /// initializes a deserialized configuration.
    ///
    /// A mounted machine runs its initial effects through its own effect
    /// handler with its own storage. A mount is entered by default when the
    /// mount node lies at or below the target vertex, that is, the vertex is
    /// the mount node or a superstate enclosing it. Entering such a mount takes
    /// the initial transition of the mounted machine: its
    /// [`Machine::initial_effect`](crate::Machine::initial_effect) runs right
    /// after the mount's entry action, even if the initial target of an
    /// enclosing superstate is `State::name(child_state)`. Every superstate of
    /// the mounted machine on the way to the leaf then lies below the vertex
    /// and runs its initial effect.
    ///
    /// The effect is never stored: it is evaluated each time it runs. Results
    /// that differ between evaluations are a logic error. They cause neither
    /// undefined behavior nor a panic, but which effects run is unspecified.
    ///
    /// The default implementation returns `None`.
    fn initial_effect(&self) -> Option<M::Effect> {
        None
    }

    /// Evaluate the initial effect of this node and run it.
    #[doc(hidden)]
    fn __run_initial_effect<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut M,
        context: &mut M::Context<'ctx, 'data>,
    ) {
        if let Some(effect) = self.initial_effect() {
            shared_storage.call_effect(&effect, context);
        }
    }

    /// Evaluate the entry effects that the initial target of this node carries.
    ///
    /// The machine merges them into the record of the entry that runs through
    /// the initial transition of this node.
    #[doc(hidden)]
    fn __initial_entries(&self) -> <M::Mounts as Mounts<M>>::Entries {
        <M::Mounts as Mounts<M>>::no_entries()
    }
}

impl<M: IntoStateMachine> Superstate<M> for () {
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut M,
        _event: &M::Event,
        _context: &mut M::Context<'ctx, 'data>,
    ) -> Outcome<M> {
        Outcome::Super
    }

    fn same_state(&self, _other: &M::Superstate<'_>) -> bool {
        true
    }
}
