//! The forwarding behind `AwaitableSubmachine`.
//!
//! Coherence rejects two blanket implementations of `AwaitableSubmachine`
//! that differ only in the associated type `Submachine::Mode`. A single
//! blanket implementation therefore forwards every method to [`Bridge`], which
//! each mode marker implements for the machines of its mode.

use super::{
    Dispatched, ExitProgress, Mounts, Submachine, SubmachineContext, SubmachineSuperstate,
};
use crate::{Machine, StateOrSuperstate};

/// The forwarding through which `AwaitableSubmachine` reaches a machine of
/// the mode `Self`.
pub trait Bridge<M: Submachine> {
    /// Return the superstate enclosing `state`, serving
    /// [`AwaitableSubmachine::state_superstate`](super::AwaitableSubmachine::state_superstate).
    fn state_superstate<'sub>(
        state: &'sub mut <M as Machine>::State,
    ) -> Option<SubmachineSuperstate<'sub, M>>
    where
        M: 'sub;

    /// Return whether two leaf states are the same, serving
    /// [`AwaitableSubmachine::state_same`](super::AwaitableSubmachine::state_same).
    fn state_same(first: &<M as Machine>::State, second: &<M as Machine>::State) -> bool;

    /// Return whether two superstates are the same, serving
    /// [`AwaitableSubmachine::superstate_same`](super::AwaitableSubmachine::superstate_same).
    fn superstate_same<'first, 'second>(
        first: &SubmachineSuperstate<'first, M>,
        second: &SubmachineSuperstate<'second, M>,
    ) -> bool
    where
        M: 'first + 'second;

    /// Return the depth of a leaf state, serving
    /// [`AwaitableSubmachine::state_depth`](super::AwaitableSubmachine::state_depth).
    fn state_depth(state: &mut <M as Machine>::State) -> usize;

    /// Return whether a leaf state is addressed by an event, serving
    /// [`AwaitableSubmachine::state_is_addressed`](super::AwaitableSubmachine::state_is_addressed).
    fn state_is_addressed(
        state: &<M as Machine>::State,
        event: <M as Submachine>::Event,
    ) -> (bool, <M as Submachine>::Event);

    /// Return whether a superstate is addressed by an event, serving
    /// [`AwaitableSubmachine::superstate_is_addressed`](super::AwaitableSubmachine::superstate_is_addressed).
    fn superstate_is_addressed<'sub>(
        superstate: &SubmachineSuperstate<'sub, M>,
        event: <M as Submachine>::Event,
    ) -> (bool, <M as Submachine>::Event)
    where
        M: 'sub;

    /// Return the depth of a superstate, serving
    /// [`AwaitableSubmachine::superstate_depth`](super::AwaitableSubmachine::superstate_depth).
    fn superstate_depth<'sub>(superstate: &SubmachineSuperstate<'sub, M>) -> usize
    where
        M: 'sub;

    /// Consume a superstate and return its parent, serving
    /// [`AwaitableSubmachine::superstate_parent`](super::AwaitableSubmachine::superstate_parent).
    fn superstate_parent<'sub>(
        superstate: SubmachineSuperstate<'sub, M>,
    ) -> Option<SubmachineSuperstate<'sub, M>>
    where
        M: 'sub;

    /// Dispatch an event to a leaf state, serving
    /// [`AwaitableSubmachine::dispatch_state`](super::AwaitableSubmachine::dispatch_state).
    fn dispatch_state<'ctx, 'data: 'ctx>(
        state: &mut <M as Machine>::State,
        shared_storage: &mut M,
        event: <M as Submachine>::Event,
        context: &mut SubmachineContext<'ctx, 'data, M>,
    ) -> impl Future<Output = Dispatched<M, <M as Submachine>::Event>>;

    /// Dispatch an event to a superstate, serving
    /// [`AwaitableSubmachine::dispatch_superstate`](super::AwaitableSubmachine::dispatch_superstate).
    fn dispatch_superstate<'ctx, 'data: 'ctx, 'sub>(
        superstate: &mut SubmachineSuperstate<'sub, M>,
        shared_storage: &mut M,
        event: <M as Submachine>::Event,
        context: &mut SubmachineContext<'ctx, 'data, M>,
    ) -> impl Future<Output = Dispatched<M, <M as Submachine>::Event>>
    where
        M: 'sub;

    /// Run the entry action of a leaf state, serving
    /// [`AwaitableSubmachine::enter_state`](super::AwaitableSubmachine::enter_state).
    fn enter_state<'ctx, 'data: 'ctx>(
        state: &mut <M as Machine>::State,
        shared_storage: &mut M,
        context: &mut SubmachineContext<'ctx, 'data, M>,
    ) -> impl Future<Output = ()>;

    /// Run the exit action of a leaf state, serving
    /// [`AwaitableSubmachine::exit_state`](super::AwaitableSubmachine::exit_state).
    fn exit_state<'ctx, 'data: 'ctx>(
        state: &mut <M as Machine>::State,
        shared_storage: &mut M,
        context: &mut SubmachineContext<'ctx, 'data, M>,
    ) -> impl Future<Output = ()>;

    /// Run the entry action of a superstate, serving
    /// [`AwaitableSubmachine::enter_superstate`](super::AwaitableSubmachine::enter_superstate).
    fn enter_superstate<'ctx, 'data: 'ctx, 'sub>(
        superstate: &mut SubmachineSuperstate<'sub, M>,
        shared_storage: &mut M,
        context: &mut SubmachineContext<'ctx, 'data, M>,
    ) -> impl Future<Output = ()>
    where
        M: 'sub;

    /// Run the exit action of a superstate, serving
    /// [`AwaitableSubmachine::exit_superstate`](super::AwaitableSubmachine::exit_superstate).
    fn exit_superstate<'ctx, 'data: 'ctx, 'sub>(
        superstate: &mut SubmachineSuperstate<'sub, M>,
        shared_storage: &mut M,
        context: &mut SubmachineContext<'ctx, 'data, M>,
    ) -> impl Future<Output = ()>
    where
        M: 'sub;

    /// Run the initial effect of the machine, serving
    /// [`AwaitableSubmachine::run_initial_effect`](super::AwaitableSubmachine::run_initial_effect).
    fn run_initial_effect<'ctx, 'data: 'ctx>(
        shared_storage: &mut M,
        context: &mut SubmachineContext<'ctx, 'data, M>,
    ) -> impl Future<Output = ()>;

    /// Run the initial effect of a superstate, serving
    /// [`AwaitableSubmachine::run_superstate_initial_effect`](super::AwaitableSubmachine::run_superstate_initial_effect).
    fn run_superstate_initial_effect<'ctx, 'data: 'ctx, 'sub>(
        superstate: &mut SubmachineSuperstate<'sub, M>,
        shared_storage: &mut M,
        context: &mut SubmachineContext<'ctx, 'data, M>,
    ) -> impl Future<Output = ()>
    where
        M: 'sub;

    /// Run an effect through the effect handler of the machine, serving
    /// [`AwaitableSubmachine::call_effect`](super::AwaitableSubmachine::call_effect).
    fn call_effect<'ctx, 'data: 'ctx>(
        shared_storage: &mut M,
        effect: &<M as Machine>::Effect,
        context: &mut SubmachineContext<'ctx, 'data, M>,
    ) -> impl Future<Output = ()>;

    /// Run the entry effect due at a depth, serving
    /// [`AwaitableSubmachine::run_entry_effect`](super::AwaitableSubmachine::run_entry_effect).
    fn run_entry_effect<'ctx, 'data: 'ctx>(
        shared_storage: &mut M,
        entries: &mut <<M as Machine>::Mounts as Mounts<M>>::Entries,
        depth: usize,
        context: &mut SubmachineContext<'ctx, 'data, M>,
    ) -> impl Future<Output = ()>;

    /// Run the innermost exit effect due at a progress, serving
    /// [`AwaitableSubmachine::run_next_due_exit`](super::AwaitableSubmachine::run_next_due_exit).
    fn run_next_due_exit<'ctx, 'data: 'ctx>(
        shared_storage: &mut M,
        exits: &mut <<M as Machine>::Mounts as Mounts<M>>::Exits,
        progress: ExitProgress,
        context: &mut SubmachineContext<'ctx, 'data, M>,
    ) -> impl Future<Output = ()>;

    /// Leave a superstate without running its exit action, serving
    /// [`AwaitableSubmachine::leave_superstate_silently`](super::AwaitableSubmachine::leave_superstate_silently).
    fn leave_superstate_silently<'sub>(
        superstate: &mut SubmachineSuperstate<'sub, M>,
        shared_storage: &mut M,
    ) where
        M: 'sub;

    /// Run the dispatch hook that precedes the handling of an event, serving
    /// [`AwaitableSubmachine::before_dispatch`](super::AwaitableSubmachine::before_dispatch).
    fn before_dispatch<'ctx, 'data: 'ctx, 'sub>(
        shared_storage: &mut M,
        node: StateOrSuperstate<'_, <M as Machine>::State, SubmachineSuperstate<'sub, M>>,
        event: &<M as Submachine>::Event,
        context: &mut SubmachineContext<'ctx, 'data, M>,
    ) -> impl Future<Output = ()>
    where
        M: 'sub;

    /// Run the dispatch hook that follows the handling of an event, serving
    /// [`AwaitableSubmachine::after_dispatch`](super::AwaitableSubmachine::after_dispatch).
    fn after_dispatch<'ctx, 'data: 'ctx, 'sub>(
        shared_storage: &mut M,
        node: StateOrSuperstate<'_, <M as Machine>::State, SubmachineSuperstate<'sub, M>>,
        event: &<M as Submachine>::Event,
        context: &mut SubmachineContext<'ctx, 'data, M>,
    ) -> impl Future<Output = ()>
    where
        M: 'sub;

    /// Run the transition hook that precedes every exit action, serving
    /// [`AwaitableSubmachine::before_transition`](super::AwaitableSubmachine::before_transition).
    fn before_transition<'ctx, 'data: 'ctx>(
        shared_storage: &mut M,
        source: &<M as Machine>::State,
        target: &<M as Machine>::State,
        context: &mut SubmachineContext<'ctx, 'data, M>,
    ) -> impl Future<Output = ()>;

    /// Run the transition hook that follows the last entry action, serving
    /// [`AwaitableSubmachine::after_transition`](super::AwaitableSubmachine::after_transition).
    fn after_transition<'ctx, 'data: 'ctx>(
        shared_storage: &mut M,
        source: &<M as Machine>::State,
        target: &<M as Machine>::State,
        context: &mut SubmachineContext<'ctx, 'data, M>,
    ) -> impl Future<Output = ()>;

    /// Return the number of mounted instances a transition stays inside, serving
    /// [`AwaitableSubmachine::internal_transition_nesting`](super::AwaitableSubmachine::internal_transition_nesting).
    fn internal_transition_nesting(
        source: &mut <M as Machine>::State,
        target: &mut <M as Machine>::State,
        exit_levels: usize,
    ) -> usize;

    /// Run the transition hooks of the mounted instances a transition stays
    /// inside before any exit action, serving
    /// [`AwaitableSubmachine::before_internal_transition`](super::AwaitableSubmachine::before_internal_transition).
    fn before_internal_transition<'ctx, 'data: 'ctx>(
        source: &mut <M as Machine>::State,
        target: &mut <M as Machine>::State,
        exit_levels: usize,
        nesting: usize,
        shared_storage: &mut M,
        context: &mut SubmachineContext<'ctx, 'data, M>,
    ) -> impl Future<Output = ()>;

    /// Run the transition hooks of the mounted instances a transition stays
    /// inside after the last entry action, serving
    /// [`AwaitableSubmachine::after_internal_transition`](super::AwaitableSubmachine::after_internal_transition).
    fn after_internal_transition<'ctx, 'data: 'ctx>(
        source: &mut <M as Machine>::State,
        target: &mut <M as Machine>::State,
        exit_levels: usize,
        nesting: usize,
        shared_storage: &mut M,
        context: &mut SubmachineContext<'ctx, 'data, M>,
    ) -> impl Future<Output = ()>;
}

// MARK: Blocking

use super::{Blocking, BlockingSubmachine, TransitionPhase};
use crate::blocking;

/// A blocking call runs when the method is called, and each future it returns
/// is ready on its first poll.
impl<M: BlockingSubmachine> Bridge<M> for Blocking {
    fn state_superstate<'sub>(
        state: &'sub mut <M as Machine>::State,
    ) -> Option<SubmachineSuperstate<'sub, M>>
    where
        M: 'sub,
    {
        blocking::State::<M>::superstate(state)
    }

    fn state_same(first: &<M as Machine>::State, second: &<M as Machine>::State) -> bool {
        blocking::State::<M>::same_state(first, second)
    }

    fn superstate_same<'first, 'second>(
        first: &SubmachineSuperstate<'first, M>,
        second: &SubmachineSuperstate<'second, M>,
    ) -> bool
    where
        M: 'first + 'second,
    {
        blocking::Superstate::<M>::same_state(first, second)
    }

    fn state_depth(state: &mut <M as Machine>::State) -> usize {
        blocking::StateExt::<M>::depth(state)
    }

    fn state_is_addressed(
        state: &<M as Machine>::State,
        event: <M as Submachine>::Event,
    ) -> (bool, <M as Submachine>::Event) {
        blocking::State::<M>::__is_addressed(state, event)
    }

    fn superstate_is_addressed<'sub>(
        superstate: &SubmachineSuperstate<'sub, M>,
        event: <M as Submachine>::Event,
    ) -> (bool, <M as Submachine>::Event)
    where
        M: 'sub,
    {
        blocking::Superstate::<M>::__is_addressed(superstate, event)
    }

    fn superstate_depth<'sub>(superstate: &SubmachineSuperstate<'sub, M>) -> usize
    where
        M: 'sub,
    {
        blocking::Superstate::<M>::__depth(superstate)
    }

    fn superstate_parent<'sub>(
        superstate: SubmachineSuperstate<'sub, M>,
    ) -> Option<SubmachineSuperstate<'sub, M>>
    where
        M: 'sub,
    {
        blocking::Superstate::<M>::__into_parent(superstate)
    }

    fn dispatch_state<'ctx, 'data: 'ctx>(
        state: &mut <M as Machine>::State,
        shared_storage: &mut M,
        event: <M as Submachine>::Event,
        context: &mut SubmachineContext<'ctx, 'data, M>,
    ) -> impl Future<Output = Dispatched<M, <M as Submachine>::Event>> {
        core::future::ready(blocking::State::<M>::__dispatch(
            state,
            shared_storage,
            event,
            context,
        ))
    }

    fn dispatch_superstate<'ctx, 'data: 'ctx, 'sub>(
        superstate: &mut SubmachineSuperstate<'sub, M>,
        shared_storage: &mut M,
        event: <M as Submachine>::Event,
        context: &mut SubmachineContext<'ctx, 'data, M>,
    ) -> impl Future<Output = Dispatched<M, <M as Submachine>::Event>>
    where
        M: 'sub,
    {
        core::future::ready(blocking::Superstate::<M>::__dispatch(
            superstate,
            shared_storage,
            event,
            context,
        ))
    }

    fn enter_state<'ctx, 'data: 'ctx>(
        state: &mut <M as Machine>::State,
        shared_storage: &mut M,
        context: &mut SubmachineContext<'ctx, 'data, M>,
    ) -> impl Future<Output = ()> {
        blocking::State::<M>::call_entry_action(state, shared_storage, context);

        core::future::ready(())
    }

    fn exit_state<'ctx, 'data: 'ctx>(
        state: &mut <M as Machine>::State,
        shared_storage: &mut M,
        context: &mut SubmachineContext<'ctx, 'data, M>,
    ) -> impl Future<Output = ()> {
        blocking::State::<M>::call_exit_action(state, shared_storage, context);

        core::future::ready(())
    }

    fn enter_superstate<'ctx, 'data: 'ctx, 'sub>(
        superstate: &mut SubmachineSuperstate<'sub, M>,
        shared_storage: &mut M,
        context: &mut SubmachineContext<'ctx, 'data, M>,
    ) -> impl Future<Output = ()>
    where
        M: 'sub,
    {
        blocking::Superstate::<M>::call_entry_action(superstate, shared_storage, context);

        core::future::ready(())
    }

    fn exit_superstate<'ctx, 'data: 'ctx, 'sub>(
        superstate: &mut SubmachineSuperstate<'sub, M>,
        shared_storage: &mut M,
        context: &mut SubmachineContext<'ctx, 'data, M>,
    ) -> impl Future<Output = ()>
    where
        M: 'sub,
    {
        blocking::Superstate::<M>::call_exit_action(superstate, shared_storage, context);

        core::future::ready(())
    }

    fn run_initial_effect<'ctx, 'data: 'ctx>(
        shared_storage: &mut M,
        context: &mut SubmachineContext<'ctx, 'data, M>,
    ) -> impl Future<Output = ()> {
        if let Some(effect) = <M as Machine>::initial_effect() {
            <M as blocking::IntoStateMachine>::call_effect(shared_storage, &effect, context);
        }

        core::future::ready(())
    }

    fn run_superstate_initial_effect<'ctx, 'data: 'ctx, 'sub>(
        superstate: &mut SubmachineSuperstate<'sub, M>,
        shared_storage: &mut M,
        context: &mut SubmachineContext<'ctx, 'data, M>,
    ) -> impl Future<Output = ()>
    where
        M: 'sub,
    {
        blocking::Superstate::<M>::__run_initial_effect(superstate, shared_storage, context);

        core::future::ready(())
    }

    fn call_effect<'ctx, 'data: 'ctx>(
        shared_storage: &mut M,
        effect: &<M as Machine>::Effect,
        context: &mut SubmachineContext<'ctx, 'data, M>,
    ) -> impl Future<Output = ()> {
        <M as blocking::IntoStateMachine>::call_effect(shared_storage, effect, context);

        core::future::ready(())
    }

    fn run_entry_effect<'ctx, 'data: 'ctx>(
        shared_storage: &mut M,
        entries: &mut <<M as Machine>::Mounts as Mounts<M>>::Entries,
        depth: usize,
        context: &mut SubmachineContext<'ctx, 'data, M>,
    ) -> impl Future<Output = ()> {
        <M as blocking::IntoStateMachine>::__run_entry_effect(
            shared_storage,
            entries,
            depth,
            context,
        );

        core::future::ready(())
    }

    fn run_next_due_exit<'ctx, 'data: 'ctx>(
        shared_storage: &mut M,
        exits: &mut <<M as Machine>::Mounts as Mounts<M>>::Exits,
        progress: ExitProgress,
        context: &mut SubmachineContext<'ctx, 'data, M>,
    ) -> impl Future<Output = ()> {
        <M as blocking::IntoStateMachine>::__run_next_due_exit(
            shared_storage,
            exits,
            progress,
            context,
        );

        core::future::ready(())
    }

    fn leave_superstate_silently<'sub>(
        superstate: &mut SubmachineSuperstate<'sub, M>,
        shared_storage: &mut M,
    ) where
        M: 'sub,
    {
        blocking::Superstate::<M>::__leave_silently(superstate, shared_storage)
    }

    fn before_dispatch<'ctx, 'data: 'ctx, 'sub>(
        shared_storage: &mut M,
        node: StateOrSuperstate<'_, <M as Machine>::State, SubmachineSuperstate<'sub, M>>,
        event: &<M as Submachine>::Event,
        context: &mut SubmachineContext<'ctx, 'data, M>,
    ) -> impl Future<Output = ()>
    where
        M: 'sub,
    {
        <M as blocking::IntoStateMachine>::before_dispatch(shared_storage, node, event, context);

        core::future::ready(())
    }

    fn after_dispatch<'ctx, 'data: 'ctx, 'sub>(
        shared_storage: &mut M,
        node: StateOrSuperstate<'_, <M as Machine>::State, SubmachineSuperstate<'sub, M>>,
        event: &<M as Submachine>::Event,
        context: &mut SubmachineContext<'ctx, 'data, M>,
    ) -> impl Future<Output = ()>
    where
        M: 'sub,
    {
        <M as blocking::IntoStateMachine>::after_dispatch(shared_storage, node, event, context);

        core::future::ready(())
    }

    fn before_transition<'ctx, 'data: 'ctx>(
        shared_storage: &mut M,
        source: &<M as Machine>::State,
        target: &<M as Machine>::State,
        context: &mut SubmachineContext<'ctx, 'data, M>,
    ) -> impl Future<Output = ()> {
        <M as blocking::IntoStateMachine>::before_transition(
            shared_storage,
            source,
            target,
            context,
        );

        core::future::ready(())
    }

    fn after_transition<'ctx, 'data: 'ctx>(
        shared_storage: &mut M,
        source: &<M as Machine>::State,
        target: &<M as Machine>::State,
        context: &mut SubmachineContext<'ctx, 'data, M>,
    ) -> impl Future<Output = ()> {
        <M as blocking::IntoStateMachine>::after_transition(
            shared_storage,
            source,
            target,
            context,
        );

        core::future::ready(())
    }

    fn internal_transition_nesting(
        source: &mut <M as Machine>::State,
        target: &mut <M as Machine>::State,
        exit_levels: usize,
    ) -> usize {
        blocking::State::<M>::__internal_transition_nesting(source, target, exit_levels)
    }

    fn before_internal_transition<'ctx, 'data: 'ctx>(
        source: &mut <M as Machine>::State,
        target: &mut <M as Machine>::State,
        exit_levels: usize,
        nesting: usize,
        shared_storage: &mut M,
        context: &mut SubmachineContext<'ctx, 'data, M>,
    ) -> impl Future<Output = ()> {
        blocking::State::<M>::__internal_transition_hook(
            source,
            target,
            exit_levels,
            nesting,
            TransitionPhase::Before,
            shared_storage,
            context,
        );

        core::future::ready(())
    }

    fn after_internal_transition<'ctx, 'data: 'ctx>(
        source: &mut <M as Machine>::State,
        target: &mut <M as Machine>::State,
        exit_levels: usize,
        nesting: usize,
        shared_storage: &mut M,
        context: &mut SubmachineContext<'ctx, 'data, M>,
    ) -> impl Future<Output = ()> {
        blocking::State::<M>::__internal_transition_hook(
            source,
            target,
            exit_levels,
            nesting,
            TransitionPhase::After,
            shared_storage,
            context,
        );

        core::future::ready(())
    }
}

// MARK: Awaitable

use super::Awaitable;
use crate::awaitable;

/// Every method delegates to the awaitable traits of the machine.
impl<M> Bridge<M> for Awaitable
where
    M: Submachine<Mode = Awaitable> + awaitable::IntoStateMachine<Event = <M as Submachine>::Event>,
{
    fn state_superstate<'sub>(
        state: &'sub mut <M as Machine>::State,
    ) -> Option<SubmachineSuperstate<'sub, M>>
    where
        M: 'sub,
    {
        awaitable::State::<M>::superstate(state)
    }

    fn state_same(first: &<M as Machine>::State, second: &<M as Machine>::State) -> bool {
        awaitable::State::<M>::same_state(first, second)
    }

    fn superstate_same<'first, 'second>(
        first: &SubmachineSuperstate<'first, M>,
        second: &SubmachineSuperstate<'second, M>,
    ) -> bool
    where
        M: 'first + 'second,
    {
        awaitable::Superstate::<M>::same_state(first, second)
    }

    fn state_depth(state: &mut <M as Machine>::State) -> usize {
        awaitable::StateExt::<M>::depth(state)
    }

    fn state_is_addressed(
        state: &<M as Machine>::State,
        event: <M as Submachine>::Event,
    ) -> (bool, <M as Submachine>::Event) {
        awaitable::State::<M>::__is_addressed(state, event)
    }

    fn superstate_is_addressed<'sub>(
        superstate: &SubmachineSuperstate<'sub, M>,
        event: <M as Submachine>::Event,
    ) -> (bool, <M as Submachine>::Event)
    where
        M: 'sub,
    {
        awaitable::Superstate::<M>::__is_addressed(superstate, event)
    }

    fn superstate_depth<'sub>(superstate: &SubmachineSuperstate<'sub, M>) -> usize
    where
        M: 'sub,
    {
        awaitable::Superstate::<M>::__depth(superstate)
    }

    fn superstate_parent<'sub>(
        superstate: SubmachineSuperstate<'sub, M>,
    ) -> Option<SubmachineSuperstate<'sub, M>>
    where
        M: 'sub,
    {
        awaitable::Superstate::<M>::superstate(superstate)
    }

    fn dispatch_state<'ctx, 'data: 'ctx>(
        state: &mut <M as Machine>::State,
        shared_storage: &mut M,
        event: <M as Submachine>::Event,
        context: &mut SubmachineContext<'ctx, 'data, M>,
    ) -> impl Future<Output = Dispatched<M, <M as Submachine>::Event>> {
        awaitable::State::<M>::__dispatch(state, shared_storage, event, context)
    }

    fn dispatch_superstate<'ctx, 'data: 'ctx, 'sub>(
        superstate: &mut SubmachineSuperstate<'sub, M>,
        shared_storage: &mut M,
        event: <M as Submachine>::Event,
        context: &mut SubmachineContext<'ctx, 'data, M>,
    ) -> impl Future<Output = Dispatched<M, <M as Submachine>::Event>>
    where
        M: 'sub,
    {
        awaitable::Superstate::<M>::__dispatch(superstate, shared_storage, event, context)
    }

    fn enter_state<'ctx, 'data: 'ctx>(
        state: &mut <M as Machine>::State,
        shared_storage: &mut M,
        context: &mut SubmachineContext<'ctx, 'data, M>,
    ) -> impl Future<Output = ()> {
        awaitable::State::<M>::call_entry_action(state, shared_storage, context)
    }

    fn exit_state<'ctx, 'data: 'ctx>(
        state: &mut <M as Machine>::State,
        shared_storage: &mut M,
        context: &mut SubmachineContext<'ctx, 'data, M>,
    ) -> impl Future<Output = ()> {
        awaitable::State::<M>::call_exit_action(state, shared_storage, context)
    }

    fn enter_superstate<'ctx, 'data: 'ctx, 'sub>(
        superstate: &mut SubmachineSuperstate<'sub, M>,
        shared_storage: &mut M,
        context: &mut SubmachineContext<'ctx, 'data, M>,
    ) -> impl Future<Output = ()>
    where
        M: 'sub,
    {
        awaitable::Superstate::<M>::call_entry_action(superstate, shared_storage, context)
    }

    fn exit_superstate<'ctx, 'data: 'ctx, 'sub>(
        superstate: &mut SubmachineSuperstate<'sub, M>,
        shared_storage: &mut M,
        context: &mut SubmachineContext<'ctx, 'data, M>,
    ) -> impl Future<Output = ()>
    where
        M: 'sub,
    {
        awaitable::Superstate::<M>::call_exit_action(superstate, shared_storage, context)
    }

    async fn run_initial_effect<'ctx, 'data: 'ctx>(
        shared_storage: &mut M,
        context: &mut SubmachineContext<'ctx, 'data, M>,
    ) {
        if let Some(effect) = <M as Machine>::initial_effect() {
            <M as awaitable::IntoStateMachine>::call_effect(shared_storage, &effect, context).await;
        }
    }

    fn run_superstate_initial_effect<'ctx, 'data: 'ctx, 'sub>(
        superstate: &mut SubmachineSuperstate<'sub, M>,
        shared_storage: &mut M,
        context: &mut SubmachineContext<'ctx, 'data, M>,
    ) -> impl Future<Output = ()>
    where
        M: 'sub,
    {
        awaitable::Superstate::<M>::__run_initial_effect(superstate, shared_storage, context)
    }

    fn call_effect<'ctx, 'data: 'ctx>(
        shared_storage: &mut M,
        effect: &<M as Machine>::Effect,
        context: &mut SubmachineContext<'ctx, 'data, M>,
    ) -> impl Future<Output = ()> {
        <M as awaitable::IntoStateMachine>::call_effect(shared_storage, effect, context)
    }

    fn run_entry_effect<'ctx, 'data: 'ctx>(
        shared_storage: &mut M,
        entries: &mut <<M as Machine>::Mounts as Mounts<M>>::Entries,
        depth: usize,
        context: &mut SubmachineContext<'ctx, 'data, M>,
    ) -> impl Future<Output = ()> {
        <M as awaitable::IntoStateMachine>::__run_entry_effect(
            shared_storage,
            entries,
            depth,
            context,
        )
    }

    fn run_next_due_exit<'ctx, 'data: 'ctx>(
        shared_storage: &mut M,
        exits: &mut <<M as Machine>::Mounts as Mounts<M>>::Exits,
        progress: ExitProgress,
        context: &mut SubmachineContext<'ctx, 'data, M>,
    ) -> impl Future<Output = ()> {
        <M as awaitable::IntoStateMachine>::__run_next_due_exit(
            shared_storage,
            exits,
            progress,
            context,
        )
    }

    fn leave_superstate_silently<'sub>(
        superstate: &mut SubmachineSuperstate<'sub, M>,
        shared_storage: &mut M,
    ) where
        M: 'sub,
    {
        awaitable::Superstate::<M>::__leave_silently(superstate, shared_storage)
    }

    fn before_dispatch<'ctx, 'data: 'ctx, 'sub>(
        shared_storage: &mut M,
        node: StateOrSuperstate<'_, <M as Machine>::State, SubmachineSuperstate<'sub, M>>,
        event: &<M as Submachine>::Event,
        context: &mut SubmachineContext<'ctx, 'data, M>,
    ) -> impl Future<Output = ()>
    where
        M: 'sub,
    {
        <M as awaitable::IntoStateMachine>::before_dispatch(shared_storage, node, event, context)
    }

    fn after_dispatch<'ctx, 'data: 'ctx, 'sub>(
        shared_storage: &mut M,
        node: StateOrSuperstate<'_, <M as Machine>::State, SubmachineSuperstate<'sub, M>>,
        event: &<M as Submachine>::Event,
        context: &mut SubmachineContext<'ctx, 'data, M>,
    ) -> impl Future<Output = ()>
    where
        M: 'sub,
    {
        <M as awaitable::IntoStateMachine>::after_dispatch(shared_storage, node, event, context)
    }

    fn before_transition<'ctx, 'data: 'ctx>(
        shared_storage: &mut M,
        source: &<M as Machine>::State,
        target: &<M as Machine>::State,
        context: &mut SubmachineContext<'ctx, 'data, M>,
    ) -> impl Future<Output = ()> {
        <M as awaitable::IntoStateMachine>::before_transition(
            shared_storage,
            source,
            target,
            context,
        )
    }

    fn after_transition<'ctx, 'data: 'ctx>(
        shared_storage: &mut M,
        source: &<M as Machine>::State,
        target: &<M as Machine>::State,
        context: &mut SubmachineContext<'ctx, 'data, M>,
    ) -> impl Future<Output = ()> {
        <M as awaitable::IntoStateMachine>::after_transition(
            shared_storage,
            source,
            target,
            context,
        )
    }

    fn internal_transition_nesting(
        source: &mut <M as Machine>::State,
        target: &mut <M as Machine>::State,
        exit_levels: usize,
    ) -> usize {
        awaitable::State::<M>::__internal_transition_nesting(source, target, exit_levels)
    }

    fn before_internal_transition<'ctx, 'data: 'ctx>(
        source: &mut <M as Machine>::State,
        target: &mut <M as Machine>::State,
        exit_levels: usize,
        nesting: usize,
        shared_storage: &mut M,
        context: &mut SubmachineContext<'ctx, 'data, M>,
    ) -> impl Future<Output = ()> {
        awaitable::State::<M>::__internal_transition_hook(
            source,
            target,
            exit_levels,
            nesting,
            TransitionPhase::Before,
            shared_storage,
            context,
        )
    }

    fn after_internal_transition<'ctx, 'data: 'ctx>(
        source: &mut <M as Machine>::State,
        target: &mut <M as Machine>::State,
        exit_levels: usize,
        nesting: usize,
        shared_storage: &mut M,
        context: &mut SubmachineContext<'ctx, 'data, M>,
    ) -> impl Future<Output = ()> {
        awaitable::State::<M>::__internal_transition_hook(
            source,
            target,
            exit_levels,
            nesting,
            TransitionPhase::After,
            shared_storage,
            context,
        )
    }
}

// MARK: Tests

#[cfg(test)]
mod tests {
    use core::convert::Infallible;

    use futures::FutureExt;
    use futures::executor::block_on;

    use super::super::{Awaitable, Blocking, Submachine, TransitionKind};
    use super::super::{AwaitableSubmachine, BlockingSubmachine, Dispatched, NodeOutcome};
    use crate::{Machine, Outcome, StateTarget, Target};

    // MARK: Lamp

    #[derive(Default)]
    struct Lamp {
        entered: u8,
        exited: u8,
    }

    #[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
    enum LampEvent {
        Toggle,
    }

    #[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
    enum LampState {
        On,
        Off,
    }

    #[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
    enum LampSuperstate {
        Powered,
    }

    impl Machine for Lamp {
        type State = LampState;
        type ExitPoint = Infallible;
        type Effect = ();
        type Mounts = ();

        fn initial() -> StateTarget<Self> {
            StateTarget::new(LampState::Off)
        }
    }

    impl crate::blocking::IntoStateMachine for Lamp {
        type Event = LampEvent;
        type Context<'ctx, 'data: 'ctx> = ();
        type Superstate<'sub> = LampSuperstate;
    }

    impl crate::blocking::State<Lamp> for LampState {
        fn call_handler<'ctx, 'data: 'ctx>(
            &mut self,
            _shared_storage: &mut Lamp,
            event: &LampEvent,
            _context: &mut (),
        ) -> Outcome<Lamp> {
            match (self, event) {
                (LampState::On, LampEvent::Toggle) => Outcome::Super,
                (LampState::Off, LampEvent::Toggle) => {
                    Outcome::Transition(Target::State(StateTarget::new(LampState::On)), ())
                }
            }
        }

        fn call_entry_action<'ctx, 'data: 'ctx>(
            &mut self,
            shared_storage: &mut Lamp,
            _context: &mut (),
        ) {
            shared_storage.entered += 1;
        }

        fn call_exit_action<'ctx, 'data: 'ctx>(
            &mut self,
            shared_storage: &mut Lamp,
            _context: &mut (),
        ) {
            shared_storage.exited += 1;
        }

        fn superstate(&mut self) -> Option<LampSuperstate> {
            match self {
                LampState::On => Some(LampSuperstate::Powered),
                LampState::Off => None,
            }
        }
    }

    impl crate::blocking::Superstate<Lamp> for LampSuperstate {
        fn call_handler<'ctx, 'data: 'ctx>(
            &mut self,
            _shared_storage: &mut Lamp,
            _event: &LampEvent,
            _context: &mut (),
        ) -> Outcome<Lamp> {
            Outcome::Transition(Target::State(StateTarget::new(LampState::Off)), ())
        }

        fn same_state(&self, _other: &LampSuperstate) -> bool {
            true
        }

        fn __depth(&self) -> usize {
            1
        }
    }

    impl Submachine for Lamp {
        type Event = LampEvent;
        type Mode = Blocking;
        type EntryPoint = Infallible;

        fn __enter(entry_point: Infallible) -> (StateTarget<Self>, ()) {
            match entry_point {}
        }

        fn __superstate_initial_entries<'sub>(_superstate: &LampSuperstate)
        where
            Self: 'sub,
        {
        }
    }

    impl BlockingSubmachine for Lamp {}

    impl AwaitableSubmachine for Lamp {}

    // MARK: Fan

    struct Fan;

    #[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
    enum FanEvent {
        Spin,
    }

    #[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
    enum FanState {
        Fast,
        Idle,
    }

    #[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
    enum FanSuperstate {
        Spinning,
        Housing,
    }

    impl Machine for Fan {
        type State = FanState;
        type ExitPoint = Infallible;
        type Effect = ();
        type Mounts = ();

        fn initial() -> StateTarget<Self> {
            StateTarget::new(FanState::Idle)
        }
    }

    impl crate::awaitable::IntoStateMachine for Fan {
        type Event = FanEvent;
        type Context<'ctx, 'data: 'ctx> = ();
        type Superstate<'sub> = FanSuperstate;
    }

    impl crate::awaitable::State<Fan> for FanState {
        async fn call_handler<'ctx, 'data: 'ctx>(
            &mut self,
            _shared_storage: &mut Fan,
            event: &FanEvent,
            _context: &mut (),
        ) -> Outcome<Fan> {
            match (self, event) {
                (FanState::Fast, FanEvent::Spin) => Outcome::Super,
                (FanState::Idle, FanEvent::Spin) => Outcome::Handled,
            }
        }

        fn superstate(&mut self) -> Option<FanSuperstate> {
            match self {
                FanState::Fast => Some(FanSuperstate::Spinning),
                FanState::Idle => None,
            }
        }
    }

    impl crate::awaitable::Superstate<Fan> for FanSuperstate {
        async fn call_handler<'ctx, 'data: 'ctx>(
            &mut self,
            _shared_storage: &mut Fan,
            _event: &FanEvent,
            _context: &mut (),
        ) -> Outcome<Fan> {
            match self {
                FanSuperstate::Spinning => {
                    Outcome::Transition(Target::State(StateTarget::new(FanState::Idle)), ())
                }
                FanSuperstate::Housing => Outcome::Super,
            }
        }

        fn superstate(self) -> Option<Self> {
            match self {
                FanSuperstate::Spinning => Some(FanSuperstate::Housing),
                FanSuperstate::Housing => None,
            }
        }

        fn same_state(&self, other: &FanSuperstate) -> bool {
            self == other
        }

        fn __depth(&self) -> usize {
            match self {
                FanSuperstate::Spinning => 2,
                FanSuperstate::Housing => 1,
            }
        }
    }

    impl Submachine for Fan {
        type Event = FanEvent;
        type Mode = Awaitable;
        type EntryPoint = Infallible;

        fn __enter(entry_point: Infallible) -> (StateTarget<Self>, ()) {
            match entry_point {}
        }

        fn __superstate_initial_entries<'sub>(_superstate: &FanSuperstate)
        where
            Self: 'sub,
        {
        }
    }

    impl AwaitableSubmachine for Fan {}

    // MARK: Tests

    #[test]
    fn blocking_leaf_dispatch_is_ready() {
        let dispatched = <Lamp as AwaitableSubmachine>::dispatch_state(
            &mut LampState::On,
            &mut Lamp::default(),
            LampEvent::Toggle,
            &mut (),
        )
        .now_or_never();

        assert_eq!(
            dispatched,
            Some(Dispatched {
                outcome: NodeOutcome::Super,
                event: LampEvent::Toggle,
            })
        );
    }

    #[test]
    fn blocking_superstate_chain() {
        assert_eq!(
            <Lamp as AwaitableSubmachine>::state_superstate(&mut LampState::On),
            Some(LampSuperstate::Powered)
        );
        assert_eq!(
            <Lamp as AwaitableSubmachine>::superstate_depth(&LampSuperstate::Powered),
            1
        );
        assert_eq!(
            <Lamp as AwaitableSubmachine>::superstate_parent(LampSuperstate::Powered),
            None
        );
        assert_eq!(
            <Lamp as AwaitableSubmachine>::state_depth(&mut LampState::On),
            2
        );
        assert_eq!(
            <Lamp as AwaitableSubmachine>::state_depth(&mut LampState::Off),
            1
        );
    }

    #[test]
    fn blocking_superstate_dispatch() {
        let mut lamp = Lamp::default();

        let dispatched = <Lamp as AwaitableSubmachine>::dispatch_superstate(
            &mut LampSuperstate::Powered,
            &mut lamp,
            LampEvent::Toggle,
            &mut (),
        )
        .now_or_never();

        assert_eq!(
            dispatched,
            Some(Dispatched {
                outcome: NodeOutcome::Transition {
                    target: StateTarget::new(LampState::Off),
                    kind: TransitionKind::External,
                    handler_offset: 0,
                    exits: Some(()),
                },
                event: LampEvent::Toggle,
            })
        );
    }

    #[test]
    fn blocking_actions_run() {
        let mut lamp = Lamp::default();

        let entered =
            <Lamp as AwaitableSubmachine>::enter_state(&mut LampState::On, &mut lamp, &mut ())
                .now_or_never();
        let exited =
            <Lamp as AwaitableSubmachine>::exit_state(&mut LampState::On, &mut lamp, &mut ())
                .now_or_never();

        assert_eq!(entered, Some(()));
        assert_eq!(exited, Some(()));
        assert_eq!(lamp.entered, 1);
        assert_eq!(lamp.exited, 1);
    }

    #[test]
    fn awaitable_superstate_chain() {
        let mut fan = Fan;

        let dispatched = block_on(<Fan as AwaitableSubmachine>::dispatch_state(
            &mut FanState::Fast,
            &mut fan,
            FanEvent::Spin,
            &mut (),
        ));

        assert_eq!(
            dispatched,
            Dispatched {
                outcome: NodeOutcome::Super,
                event: FanEvent::Spin,
            }
        );
        assert_eq!(
            <Fan as AwaitableSubmachine>::state_superstate(&mut FanState::Fast),
            Some(FanSuperstate::Spinning)
        );
        assert_eq!(
            <Fan as AwaitableSubmachine>::superstate_depth(&FanSuperstate::Spinning),
            2
        );
        assert_eq!(
            <Fan as AwaitableSubmachine>::superstate_parent(FanSuperstate::Spinning),
            Some(FanSuperstate::Housing)
        );
        assert_eq!(
            <Fan as AwaitableSubmachine>::superstate_parent(FanSuperstate::Housing),
            None
        );

        let lifted = block_on(<Fan as AwaitableSubmachine>::dispatch_superstate(
            &mut FanSuperstate::Spinning,
            &mut fan,
            FanEvent::Spin,
            &mut (),
        ));

        assert_eq!(
            lifted,
            Dispatched {
                outcome: NodeOutcome::Transition {
                    target: StateTarget::new(FanState::Idle),
                    kind: TransitionKind::External,
                    handler_offset: 0,
                    exits: Some(()),
                },
                event: FanEvent::Spin,
            }
        );
    }
}
