//! Hook adapters for plain functions, shared by both modes.
//!
//! A machine's hooks are written as ordinary functions that may or may not take
//! the context. The adapters in this module call such a function through one
//! trait method, so generated code does not need to know the function's shape.
//! They are bounded by [`Machine`] alone, which both the blocking and the
//! awaitable mode build on, and therefore serve a machine of either mode. The
//! `Superstate` parameter of [`DispatchHook`] and [`CompletionHook`] carries the
//! superstate type of the machine's mode, which the module itself never names.
//!
//! The adapters are reachable as `sotu::blocking::DispatchHook`,
//! `sotu::blocking::CompletionHook` and `sotu::blocking::TransitionHook`. The
//! awaitable hook traits accept every function that these adapters accept.

use crate::private::{WithContext, WithoutContext};
use crate::{Machine, StateOrSuperstate};

// MARK: Dispatch Hooks

/// Call a dispatch hook function, with or without a context parameter.
///
/// Implemented for every function that takes the shared storage, the visited
/// node and the event, optionally followed by the context. Code generated for
/// a machine cannot tell from a hook's path whether the hook takes the context,
/// so it calls [`call_dispatch_hook`](DispatchHook::call_dispatch_hook) and
/// lets the compiler pick the impl.
///
/// The trait serves machines of either mode. `Superstate` is the superstate
/// type of the machine's mode, and the compiler infers it from the hook
/// function or from the node that is passed in. The awaitable hook traits
/// accept every function that this trait accepts.
///
/// The `Arity` marker is [`WithoutContext`] or [`WithContext`]. A function
/// matches exactly one of the two, so the marker is always inferred. A hook
/// without a context parameter never sees the context.
pub trait DispatchHook<'ctx, 'data: 'ctx, M: Machine, Superstate, Arity> {
    /// Call the hook for `node` and `event`, forwarding `context` if the hook
    /// takes it.
    fn call_dispatch_hook(
        &self,
        shared_storage: &mut M,
        node: StateOrSuperstate<'_, M::State, Superstate>,
        event: &M::Event,
        context: &mut M::Context<'ctx, 'data>,
    );
}

impl<'ctx, 'data: 'ctx, M, Superstate, F> DispatchHook<'ctx, 'data, M, Superstate, WithoutContext>
    for F
where
    M: Machine,
    F: Fn(&mut M, StateOrSuperstate<'_, M::State, Superstate>, &M::Event),
{
    fn call_dispatch_hook(
        &self,
        shared_storage: &mut M,
        node: StateOrSuperstate<'_, M::State, Superstate>,
        event: &M::Event,
        _context: &mut M::Context<'ctx, 'data>,
    ) {
        self(shared_storage, node, event);
    }
}

impl<'ctx, 'data: 'ctx, M, Superstate, F> DispatchHook<'ctx, 'data, M, Superstate, WithContext>
    for F
where
    M: Machine,
    F: Fn(
        &mut M,
        StateOrSuperstate<'_, M::State, Superstate>,
        &M::Event,
        &mut M::Context<'ctx, 'data>,
    ),
{
    fn call_dispatch_hook(
        &self,
        shared_storage: &mut M,
        node: StateOrSuperstate<'_, M::State, Superstate>,
        event: &M::Event,
        context: &mut M::Context<'ctx, 'data>,
    ) {
        self(shared_storage, node, event, context);
    }
}

// MARK: Completion Hooks

/// Call a completion hook function, with or without a context parameter.
///
/// Implemented for every function that takes the shared storage and the
/// completing node, optionally followed by the context. Code generated for a
/// machine cannot tell from a hook's path whether the hook takes the context,
/// so it calls [`call_completion_hook`](CompletionHook::call_completion_hook)
/// and lets the compiler pick the impl.
///
/// The trait serves machines of either mode. `Superstate` is the superstate
/// type of the machine's mode, and the compiler infers it from the hook
/// function or from the node that is passed in. The awaitable hook traits
/// accept every function that this trait accepts.
///
/// The `Arity` marker is [`WithoutContext`] or [`WithContext`]. A function
/// matches exactly one of the two, so the marker is always inferred. A hook
/// without a context parameter never sees the context.
pub trait CompletionHook<'ctx, 'data: 'ctx, M: Machine, Superstate, Arity> {
    /// Call the hook for the completing `node`, forwarding `context` if the
    /// hook takes it.
    fn call_completion_hook(
        &self,
        shared_storage: &mut M,
        node: StateOrSuperstate<'_, M::State, Superstate>,
        context: &mut M::Context<'ctx, 'data>,
    );
}

impl<'ctx, 'data: 'ctx, M, Superstate, F> CompletionHook<'ctx, 'data, M, Superstate, WithoutContext>
    for F
where
    M: Machine,
    F: Fn(&mut M, StateOrSuperstate<'_, M::State, Superstate>),
{
    fn call_completion_hook(
        &self,
        shared_storage: &mut M,
        node: StateOrSuperstate<'_, M::State, Superstate>,
        _context: &mut M::Context<'ctx, 'data>,
    ) {
        self(shared_storage, node);
    }
}

impl<'ctx, 'data: 'ctx, M, Superstate, F> CompletionHook<'ctx, 'data, M, Superstate, WithContext>
    for F
where
    M: Machine,
    F: Fn(&mut M, StateOrSuperstate<'_, M::State, Superstate>, &mut M::Context<'ctx, 'data>),
{
    fn call_completion_hook(
        &self,
        shared_storage: &mut M,
        node: StateOrSuperstate<'_, M::State, Superstate>,
        context: &mut M::Context<'ctx, 'data>,
    ) {
        self(shared_storage, node, context);
    }
}

// MARK: Transition Hooks

/// Call a transition hook function, with or without a context parameter.
///
/// Implemented for every function that takes the shared storage, the source
/// state and the target state, optionally followed by the context. It exists
/// for the same reason as [`DispatchHook`]: generated code calls
/// [`call_transition_hook`](TransitionHook::call_transition_hook) and the
/// compiler infers the `Arity` marker, which is [`WithoutContext`] or
/// [`WithContext`]. A hook without a context parameter never sees the context.
///
/// The trait serves machines of either mode, and the awaitable hook traits
/// accept every function that this trait accepts. Transition hooks see no
/// superstate, so the trait has no `Superstate` parameter.
pub trait TransitionHook<'ctx, 'data: 'ctx, M: Machine, Arity> {
    /// Call the hook for a transition from `source` to `target`, forwarding
    /// `context` if the hook takes it.
    fn call_transition_hook(
        &self,
        shared_storage: &mut M,
        source: &M::State,
        target: &M::State,
        context: &mut M::Context<'ctx, 'data>,
    );
}

impl<'ctx, 'data: 'ctx, M, F> TransitionHook<'ctx, 'data, M, WithoutContext> for F
where
    M: Machine,
    F: Fn(&mut M, &M::State, &M::State),
{
    fn call_transition_hook(
        &self,
        shared_storage: &mut M,
        source: &M::State,
        target: &M::State,
        _context: &mut M::Context<'ctx, 'data>,
    ) {
        self(shared_storage, source, target);
    }
}

impl<'ctx, 'data: 'ctx, M, F> TransitionHook<'ctx, 'data, M, WithContext> for F
where
    M: Machine,
    F: Fn(&mut M, &M::State, &M::State, &mut M::Context<'ctx, 'data>),
{
    fn call_transition_hook(
        &self,
        shared_storage: &mut M,
        source: &M::State,
        target: &M::State,
        context: &mut M::Context<'ctx, 'data>,
    ) {
        self(shared_storage, source, target, context);
    }
}
