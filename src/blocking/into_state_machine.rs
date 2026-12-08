use crate::private::{self, Mounts};
use crate::{Machine, StateOrSuperstate};

use super::{State, Superstate};

/// Describe a state machine whose shared storage is `Self`.
///
/// The implementing type holds the storage that every state and superstate can
/// access mutably while handling an event. The associated types name the
/// machine's event, context and superstates. The supertrait [`Machine`] names
/// its leaf states, its exit points, its effects and its initial target, and
/// its leaf states implement [`State`].
///
/// Superstates are built on demand from the active leaf state through
/// [`State::superstate`], so [`Self::Superstate`] may borrow the leaf's local
/// storage for the lifetime `'sub`.
///
/// Contexts take two lifetimes because `&'a mut T` is invariant in `T`: with a
/// single lifetime, a context such as `&'a mut Writer<'a>` could not be
/// rebuilt for each event inside a loop.
///
/// The six hooks observe dispatch, transitions and completions without
/// influencing them. Each defaults to doing nothing.
///
/// [`Self::Superstate`]: IntoStateMachine::Superstate
pub trait IntoStateMachine: Machine<State: State<Self>> {
    /// The event type handled by the machine.
    type Event;

    /// The context handed to every handler, entry action and exit action.
    type Context<'ctx, 'data: 'ctx>;

    /// The superstates of the machine, borrowing local storage from the
    /// active leaf state for `'sub`.
    ///
    /// The bound `Self: 'sub` covers every parameter the state type can
    /// mention, because every parameter of an implementation appears in `Self`.
    type Superstate<'sub>: Superstate<Self>
    where
        Self: 'sub;

    /// Observe `event` just before `node` handles it.
    fn before_dispatch<'ctx, 'data: 'ctx>(
        &mut self,
        _node: StateOrSuperstate<'_, Self::State, Self::Superstate<'_>>,
        _event: &Self::Event,
        _context: &mut Self::Context<'ctx, 'data>,
    ) {
    }

    /// Observe `event` just after `node` handled it.
    fn after_dispatch<'ctx, 'data: 'ctx>(
        &mut self,
        _node: StateOrSuperstate<'_, Self::State, Self::Superstate<'_>>,
        _event: &Self::Event,
        _context: &mut Self::Context<'ctx, 'data>,
    ) {
    }

    /// Observe a transition from `source` to `target` just before any exit
    /// action runs.
    fn before_transition<'ctx, 'data: 'ctx>(
        &mut self,
        _source: &Self::State,
        _target: &Self::State,
        _context: &mut Self::Context<'ctx, 'data>,
    ) {
    }

    /// Observe a transition from `source` to `target` just after the last
    /// entry action ran.
    fn after_transition<'ctx, 'data: 'ctx>(
        &mut self,
        _source: &Self::State,
        _target: &Self::State,
        _context: &mut Self::Context<'ctx, 'data>,
    ) {
    }

    /// Observe `node` just before its completion function runs.
    ///
    /// Fires for every completing node, including one that has no completion
    /// function, and never for the completion of the root machine.
    fn before_completion<'ctx, 'data: 'ctx>(
        &mut self,
        _node: StateOrSuperstate<'_, Self::State, Self::Superstate<'_>>,
        _context: &mut Self::Context<'ctx, 'data>,
    ) {
    }

    /// Observe `node` just after its completion function ran.
    ///
    /// Fires for every completing node, including one that has no completion
    /// function, and never for the completion of the root machine.
    fn after_completion<'ctx, 'data: 'ctx>(
        &mut self,
        _node: StateOrSuperstate<'_, Self::State, Self::Superstate<'_>>,
        _context: &mut Self::Context<'ctx, 'data>,
    ) {
    }

    /// Run `effect`, the effect of a transition or of an initial transition.
    ///
    /// A handler's [`Outcome::Transition`](crate::Outcome::Transition) or
    /// [`Outcome::LocalTransition`](crate::Outcome::LocalTransition) carries an
    /// effect that runs between exit and entry actions. Initial effects come
    /// from [`Machine::initial_effect`] and [`Superstate::initial_effect`].
    /// The default does nothing.
    fn call_effect<'ctx, 'data: 'ctx>(
        &mut self,
        _effect: &Self::Effect,
        _context: &mut Self::Context<'ctx, 'data>,
    ) {
    }

    /// Run the entry effect that `entries` carries for the level at `depth` and
    /// remove it from the record once its handler completed.
    ///
    /// The default does nothing, because the record of a machine without mounts
    /// carries no entry effect.
    #[doc(hidden)]
    fn __run_entry_effect<'ctx, 'data: 'ctx>(
        &mut self,
        _entries: &mut <Self::Mounts as private::Mounts<Self>>::Entries,
        _depth: usize,
        _context: &mut Self::Context<'ctx, 'data>,
    ) {
    }

    /// Run the innermost effect of `exits` that is due at `progress` and remove
    /// it from the record.
    #[doc(hidden)]
    fn __run_next_due_exit<'ctx, 'data: 'ctx>(
        &mut self,
        exits: &mut <Self::Mounts as private::Mounts<Self>>::Exits,
        progress: private::ExitProgress,
        context: &mut Self::Context<'ctx, 'data>,
    ) {
        if progress.own_effect_is_due()
            && let Some(effect) = <Self::Mounts as Mounts<Self>>::own_effect(exits)
        {
            self.call_effect(effect, context);
            <Self::Mounts as Mounts<Self>>::clear_own_effect(exits);
        }
    }
}
