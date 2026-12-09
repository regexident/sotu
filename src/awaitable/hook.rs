use crate::StateOrSuperstate;
use crate::private::{AsyncWithContext, AsyncWithoutContext};
use crate::private::{WithContext, WithoutContext};

use super::IntoStateMachine;

// MARK: Dispatch Hooks

/// Call a dispatch hook function, with or without a context parameter, and
/// return a future that completes when the hook has run.
///
/// Implemented for every function that takes the shared storage, the visited
/// node and the event, optionally followed by the context. Code generated for
/// a machine cannot tell from a hook's path what shape the hook has, so it
/// awaits [`call_dispatch_hook`](DispatchHook::call_dispatch_hook) and lets
/// the compiler pick the impl. A hook without a context parameter never sees
/// the context.
///
/// For a plain function returning `()`, the `Arity` marker is
/// [`WithoutContext`] or [`WithContext`]. Such a function matches exactly one
/// of the two, so the marker is always inferred. A plain hook runs to
/// completion before the call returns, and the returned future is ready.
///
/// An `async` function is accepted as well, with the `Arity` marker
/// [`AsyncWithoutContext`] or [`AsyncWithContext`], and the returned future is
/// the hook's own. The plain and `async` markers never compete: a plain
/// function returning `()` never implements [`AsyncFn`], because `()` is not a
/// future, and an `async` function returns a future, never `()`.
pub trait DispatchHook<'ctx, 'data: 'ctx, M: IntoStateMachine, Arity> {
    /// Call the hook for `node` and `event`, forwarding `context` if the hook
    /// takes it.
    fn call_dispatch_hook(
        &self,
        shared_storage: &mut M,
        node: StateOrSuperstate<'_, M::State, M::Superstate<'_>>,
        event: &M::Event,
        context: &mut M::Context<'ctx, 'data>,
    ) -> impl Future<Output = ()>;
}

impl<'ctx, 'data: 'ctx, M, F> DispatchHook<'ctx, 'data, M, WithoutContext> for F
where
    M: IntoStateMachine,
    F: Fn(&mut M, StateOrSuperstate<'_, M::State, M::Superstate<'_>>, &M::Event),
{
    fn call_dispatch_hook(
        &self,
        shared_storage: &mut M,
        node: StateOrSuperstate<'_, M::State, M::Superstate<'_>>,
        event: &M::Event,
        _context: &mut M::Context<'ctx, 'data>,
    ) -> impl Future<Output = ()> {
        self(shared_storage, node, event);

        core::future::ready(())
    }
}

impl<'ctx, 'data: 'ctx, M, F> DispatchHook<'ctx, 'data, M, WithContext> for F
where
    M: IntoStateMachine,
    F: Fn(
        &mut M,
        StateOrSuperstate<'_, M::State, M::Superstate<'_>>,
        &M::Event,
        &mut M::Context<'ctx, 'data>,
    ),
{
    fn call_dispatch_hook(
        &self,
        shared_storage: &mut M,
        node: StateOrSuperstate<'_, M::State, M::Superstate<'_>>,
        event: &M::Event,
        context: &mut M::Context<'ctx, 'data>,
    ) -> impl Future<Output = ()> {
        self(shared_storage, node, event, context);

        core::future::ready(())
    }
}

impl<'ctx, 'data: 'ctx, M, F> DispatchHook<'ctx, 'data, M, AsyncWithoutContext> for F
where
    M: IntoStateMachine,
    F: AsyncFn(&mut M, StateOrSuperstate<'_, M::State, M::Superstate<'_>>, &M::Event),
{
    fn call_dispatch_hook(
        &self,
        shared_storage: &mut M,
        node: StateOrSuperstate<'_, M::State, M::Superstate<'_>>,
        event: &M::Event,
        _context: &mut M::Context<'ctx, 'data>,
    ) -> impl Future<Output = ()> {
        self(shared_storage, node, event)
    }
}

impl<'ctx, 'data: 'ctx, M, F> DispatchHook<'ctx, 'data, M, AsyncWithContext> for F
where
    M: IntoStateMachine,
    F: AsyncFn(
        &mut M,
        StateOrSuperstate<'_, M::State, M::Superstate<'_>>,
        &M::Event,
        &mut M::Context<'ctx, 'data>,
    ),
{
    fn call_dispatch_hook(
        &self,
        shared_storage: &mut M,
        node: StateOrSuperstate<'_, M::State, M::Superstate<'_>>,
        event: &M::Event,
        context: &mut M::Context<'ctx, 'data>,
    ) -> impl Future<Output = ()> {
        self(shared_storage, node, event, context)
    }
}

// MARK: Completion Hooks

/// Call a completion hook function, with or without a context parameter, and
/// return a future that completes when the hook has run.
///
/// Implemented for every function that takes the shared storage and the
/// completing node, optionally followed by the context. It exists for the
/// same reason as [`DispatchHook`]: generated code awaits
/// [`call_completion_hook`](CompletionHook::call_completion_hook) and lets
/// the compiler pick the impl. A hook without a context parameter never sees
/// the context.
///
/// For a plain function returning `()`, the `Arity` marker is
/// [`WithoutContext`] or [`WithContext`]. Such a function matches exactly one
/// of the two, so the marker is always inferred. A plain hook runs to
/// completion before the call returns, and the returned future is ready.
///
/// An `async` function is accepted as well, with the `Arity` marker
/// [`AsyncWithoutContext`] or [`AsyncWithContext`], and the returned future is
/// the hook's own. As with [`DispatchHook`], the plain and `async` markers
/// never compete, so every function matches exactly one marker.
pub trait CompletionHook<'ctx, 'data: 'ctx, M: IntoStateMachine, Arity> {
    /// Call the hook for the completing `node`, forwarding `context` if the
    /// hook takes it.
    fn call_completion_hook(
        &self,
        shared_storage: &mut M,
        node: StateOrSuperstate<'_, M::State, M::Superstate<'_>>,
        context: &mut M::Context<'ctx, 'data>,
    ) -> impl Future<Output = ()>;
}

impl<'ctx, 'data: 'ctx, M, F> CompletionHook<'ctx, 'data, M, WithoutContext> for F
where
    M: IntoStateMachine,
    F: Fn(&mut M, StateOrSuperstate<'_, M::State, M::Superstate<'_>>),
{
    fn call_completion_hook(
        &self,
        shared_storage: &mut M,
        node: StateOrSuperstate<'_, M::State, M::Superstate<'_>>,
        _context: &mut M::Context<'ctx, 'data>,
    ) -> impl Future<Output = ()> {
        self(shared_storage, node);

        core::future::ready(())
    }
}

impl<'ctx, 'data: 'ctx, M, F> CompletionHook<'ctx, 'data, M, WithContext> for F
where
    M: IntoStateMachine,
    F: Fn(&mut M, StateOrSuperstate<'_, M::State, M::Superstate<'_>>, &mut M::Context<'ctx, 'data>),
{
    fn call_completion_hook(
        &self,
        shared_storage: &mut M,
        node: StateOrSuperstate<'_, M::State, M::Superstate<'_>>,
        context: &mut M::Context<'ctx, 'data>,
    ) -> impl Future<Output = ()> {
        self(shared_storage, node, context);

        core::future::ready(())
    }
}

impl<'ctx, 'data: 'ctx, M, F> CompletionHook<'ctx, 'data, M, AsyncWithoutContext> for F
where
    M: IntoStateMachine,
    F: AsyncFn(&mut M, StateOrSuperstate<'_, M::State, M::Superstate<'_>>),
{
    fn call_completion_hook(
        &self,
        shared_storage: &mut M,
        node: StateOrSuperstate<'_, M::State, M::Superstate<'_>>,
        _context: &mut M::Context<'ctx, 'data>,
    ) -> impl Future<Output = ()> {
        self(shared_storage, node)
    }
}

impl<'ctx, 'data: 'ctx, M, F> CompletionHook<'ctx, 'data, M, AsyncWithContext> for F
where
    M: IntoStateMachine,
    F: AsyncFn(
        &mut M,
        StateOrSuperstate<'_, M::State, M::Superstate<'_>>,
        &mut M::Context<'ctx, 'data>,
    ),
{
    fn call_completion_hook(
        &self,
        shared_storage: &mut M,
        node: StateOrSuperstate<'_, M::State, M::Superstate<'_>>,
        context: &mut M::Context<'ctx, 'data>,
    ) -> impl Future<Output = ()> {
        self(shared_storage, node, context)
    }
}

// MARK: Transition Hooks

/// Call a transition hook function, with or without a context parameter, and
/// return a future that completes when the hook has run.
///
/// Implemented for every function that takes the shared storage, the source
/// state and the target state, optionally followed by the context. It exists
/// for the same reason as [`DispatchHook`]: generated code awaits
/// [`call_transition_hook`](TransitionHook::call_transition_hook) and lets
/// the compiler pick the impl. A hook without a context parameter never sees
/// the context.
///
/// For a plain function returning `()`, the `Arity` marker is
/// [`WithoutContext`] or [`WithContext`], and the returned future is ready.
/// An `async` function is accepted as well, with the `Arity` marker
/// [`AsyncWithoutContext`] or [`AsyncWithContext`], and the returned future is
/// the hook's own. As with [`DispatchHook`], every function matches exactly
/// one marker, so the marker is always inferred.
pub trait TransitionHook<'ctx, 'data: 'ctx, M: IntoStateMachine, Arity> {
    /// Call the hook for a transition from `source` to `target`, forwarding
    /// `context` if the hook takes it.
    fn call_transition_hook(
        &self,
        shared_storage: &mut M,
        source: &M::State,
        target: &M::State,
        context: &mut M::Context<'ctx, 'data>,
    ) -> impl Future<Output = ()>;
}

impl<'ctx, 'data: 'ctx, M, F> TransitionHook<'ctx, 'data, M, WithoutContext> for F
where
    M: IntoStateMachine,
    F: Fn(&mut M, &M::State, &M::State),
{
    fn call_transition_hook(
        &self,
        shared_storage: &mut M,
        source: &M::State,
        target: &M::State,
        _context: &mut M::Context<'ctx, 'data>,
    ) -> impl Future<Output = ()> {
        self(shared_storage, source, target);

        core::future::ready(())
    }
}

impl<'ctx, 'data: 'ctx, M, F> TransitionHook<'ctx, 'data, M, WithContext> for F
where
    M: IntoStateMachine,
    F: Fn(&mut M, &M::State, &M::State, &mut M::Context<'ctx, 'data>),
{
    fn call_transition_hook(
        &self,
        shared_storage: &mut M,
        source: &M::State,
        target: &M::State,
        context: &mut M::Context<'ctx, 'data>,
    ) -> impl Future<Output = ()> {
        self(shared_storage, source, target, context);

        core::future::ready(())
    }
}

impl<'ctx, 'data: 'ctx, M, F> TransitionHook<'ctx, 'data, M, AsyncWithoutContext> for F
where
    M: IntoStateMachine,
    F: AsyncFn(&mut M, &M::State, &M::State),
{
    fn call_transition_hook(
        &self,
        shared_storage: &mut M,
        source: &M::State,
        target: &M::State,
        _context: &mut M::Context<'ctx, 'data>,
    ) -> impl Future<Output = ()> {
        self(shared_storage, source, target)
    }
}

impl<'ctx, 'data: 'ctx, M, F> TransitionHook<'ctx, 'data, M, AsyncWithContext> for F
where
    M: IntoStateMachine,
    F: AsyncFn(&mut M, &M::State, &M::State, &mut M::Context<'ctx, 'data>),
{
    fn call_transition_hook(
        &self,
        shared_storage: &mut M,
        source: &M::State,
        target: &M::State,
        context: &mut M::Context<'ctx, 'data>,
    ) -> impl Future<Output = ()> {
        self(shared_storage, source, target, context)
    }
}
