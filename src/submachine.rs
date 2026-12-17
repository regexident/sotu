//! The operations that run a submachine state for its parent.
//!
//! A submachine state is a leaf of its parent machine. It refers to another
//! machine, the child, which has its own states, history and effect function.
//! The child is a machine in its own right and never sees its parent. The
//! parent reaches the child only through four operations: the parent offers an
//! event to the child, enters the child, exits the child, and asks whether the
//! child completed. Each operation is a function that takes a binding type.
//! The binding names the child and the other things that the parent supplies.
//! The module [`blocking`] has the operations and the binding trait for a
//! parent and a child that do not suspend. The module [`awaitable`] has them for
//! a parent that can suspend.
//!
//! The types of this module are the results of the operations. They do not
//! depend on the way that a machine runs.
//!
//! # Storage
//!
//! The parent keeps these parts of a submachine state, and the child keeps
//! nothing outside of them:
//!
//! - The data and the history of the child are in a field of the parent. The
//!   field has the type [`Submachine`]. It lives as long as the parent, so it
//!   keeps the data and the history while the child is not active.
//! - The configuration of the child is in the variant of the submachine state.
//!   The variant holds the leaf of the child, or an `Option` of it if the
//!   parent wants a variant for a target that holds no leaf. A transition to a
//!   submachine state enters the child by default or through an entry point of
//!   the child. In both cases it ignores the leaf that the variant holds. The
//!   binding turns the variant into the leaf of the child and back.
//!
//! Two submachine states of one parent have separate fields and configurations,
//! also if their children have the same type. The history store of the parent
//! holds the history of the composite states of the parent only.
//!
//! # Events, errors and context
//!
//! An event crosses the boundary of a submachine state through an
//! [`EventMap`](crate::EventMap). The map either turns an event of the parent
//! into an event of the child, or it gives the event back to the parent
//! unchanged. A child that does not handle an event gives the event back, and
//! the map turns it into an event of the parent again. The parent then offers
//! it to the handler of the submachine state and to its composite states.
//!
//! The error type of the parent is a type that the error type of the child
//! converts into with [`From`]. The operations convert the errors of the child
//! at the boundary, at every level of nesting.
//!
//! The child receives the context of the parent.
//!
//! # Modes
//!
//! A machine is a blocking machine or an awaitable machine, and it implements
//! one of [`blocking::Behavior`](crate::blocking::Behavior) and
//! [`awaitable::Behavior`](crate::awaitable::Behavior), not both. The mode of a
//! child is the trait that the child implements.
//!
//! - A blocking parent has a blocking child. The module [`blocking`] has its
//!   operations.
//! - An awaitable parent has a blocking child or an awaitable child. The module
//!   [`awaitable`] has its operations. The operations run the functions of a
//!   blocking child in place, and they await the functions of an awaitable
//!   child. The operation finds the mode of the child from the child, so the
//!   parent does not name it.
//!
//! A blocking parent cannot have an awaitable child, because a blocking child is
//! the only one that a blocking binding accepts. The compiler rejects a binding
//! of a blocking parent that names an awaitable child with an unsatisfied
//! bound:
//!
//! ```compile_fail,E0277
//! use core::marker::PhantomData;
//!
//! use sotu::submachine::blocking::Binding;
//! use sotu::{EventMap, Never, Submachine, awaitable, blocking};
//!
//! struct Map;
//!
//! impl<P, C> EventMap<P, C> for Map {
//! #   fn project(event: P) -> Result<C, P> {
//! #       Err(event)
//! #   }
//! #
//! #   fn embed(_event: C) -> P {
//! #       loop {}
//! #   }
//! }
//!
//! struct Dock<P, C>(PhantomData<(P, C)>);
//!
//! // The parent is blocking, and the child is awaitable.
//! impl<P, C> Binding<P> for Dock<P, C>
//! where
//!     P: blocking::Behavior,
//!     C: awaitable::Behavior<ExitPoint = Never>,
//! {
//!     type Child = C;
//! #   type Events = Map;
//! #
//! #   fn submachine(_parent: &P) -> &Submachine<C> {
//! #       loop {}
//! #   }
//! #
//! #   fn submachine_mut(_parent: &mut P) -> &mut Submachine<C> {
//! #       loop {}
//! #   }
//! #
//! #   fn context<'a, 'ctx, 'data: 'ctx>(
//! #       _context: &'a mut P::Context<'ctx, 'data>,
//! #   ) -> &'a mut C::Context<'ctx, 'data> {
//! #       loop {}
//! #   }
//! #
//! #   fn state(_leaf: C::State) -> P::State {
//! #       loop {}
//! #   }
//! #
//! #   fn leaf(_state: P::State) -> Option<C::State> {
//! #       loop {}
//! #   }
//! }
//! ```
//!
//! The same binding compiles if the child is a blocking machine:
//!
//! ```
//! use core::marker::PhantomData;
//!
//! use sotu::submachine::blocking::Binding;
//! use sotu::{EventMap, Never, Submachine, blocking};
//!
//! struct Map;
//!
//! impl<P, C> EventMap<P, C> for Map {
//! #   fn project(event: P) -> Result<C, P> {
//! #       Err(event)
//! #   }
//! #
//! #   fn embed(_event: C) -> P {
//! #       loop {}
//! #   }
//! }
//!
//! struct Dock<P, C>(PhantomData<(P, C)>);
//!
//! // The parent and the child are blocking.
//! impl<P, C> Binding<P> for Dock<P, C>
//! where
//!     P: blocking::Behavior,
//!     C: blocking::Behavior<ExitPoint = Never>,
//! {
//!     type Child = C;
//! #   type Events = Map;
//! #
//! #   fn submachine(_parent: &P) -> &Submachine<C> {
//! #       loop {}
//! #   }
//! #
//! #   fn submachine_mut(_parent: &mut P) -> &mut Submachine<C> {
//! #       loop {}
//! #   }
//! #
//! #   fn context<'a, 'ctx, 'data: 'ctx>(
//! #       _context: &'a mut P::Context<'ctx, 'data>,
//! #   ) -> &'a mut C::Context<'ctx, 'data> {
//! #       loop {}
//! #   }
//! #
//! #   fn state(_leaf: C::State) -> P::State {
//! #       loop {}
//! #   }
//! #
//! #   fn leaf(_state: P::State) -> Option<C::State> {
//! #       loop {}
//! #   }
//! }
//! ```
//!
//! # Failures
//!
//! A failure during the selection of the child is a failure of the selection of
//! the parent. A failure of a behavior in a transition that the child selected
//! is a failure of the child. If the child has a recovery function, the child
//! recovers inside its submachine state, which stays active. Otherwise the
//! failure is a failure of the parent. A failure while the parent enters or
//! exits the child is always a failure of the parent, also if the child has a
//! recovery function.

pub mod awaitable;
pub mod blocking;
mod report;

use crate::Machine;

/// What happened to an event that a parent offered to the child of a
/// submachine state.
///
/// The child runs the transition that it selected, and the completion events
/// that the transition causes, before the operation returns. The values of this
/// type say what the parent does next.
pub enum Dispatched<P: Machine> {
    /// The child did not handle the event, or the event map did not turn it
    /// into an event of the child.
    ///
    /// The event is the event of the parent, as it was before the operation.
    /// The parent offers it to the handler of the submachine state next.
    Unhandled(P::Event),

    /// The child ran an internal transition. The configuration of the child did
    /// not change.
    Consumed,

    /// The child deferred the event. The event is the event of the parent. It
    /// goes back to the caller, who stores it.
    Deferred(P::Event),

    /// The child ran a transition and is active in a stable configuration.
    Transitioned,

    /// The child ran a transition and reached a final state in its top region,
    /// where it stays. The parent raises the completion event of the submachine
    /// state.
    Completed,

    /// A transition of the child went to the terminate pseudostate. The child
    /// ran the effect of the transition and no exit behavior. The root machine
    /// ends.
    Terminated,
}

/// The reason why the child of a submachine state failed to handle an event.
///
/// The error is in the error type of the parent in each variant.
pub enum DispatchFailure<P: Machine> {
    /// A handler of the child failed during selection. No further function
    /// ran, and the configuration of the child did not change.
    Selection {
        /// The error that the handler returned.
        error: P::Error,

        /// The event of the parent that the operation was handling.
        event: P::Event,
    },

    /// A completion function of the child failed. The child stays active in the
    /// state that it entered last.
    Completion(P::Error),

    /// A behavior failed in a transition that the child selected, and the child
    /// recovered. The child is active in the recovery target of its recovery
    /// function, and the submachine state stays active. The error is the
    /// error of the behavior that failed first.
    Recovered(P::Error),

    /// A behavior failed in a transition that the child selected, and the child
    /// could not recover. The child has no recovery function, or its recovery
    /// target did not enter. The child has no configuration. The failure is a
    /// failure of the transition of the parent.
    Execution(P::Error),

    /// A behavior failed in a transition that the child selected, and the
    /// recovery target of the child is the terminate pseudostate. The root
    /// machine ends. The error is the error of the behavior that failed first.
    Terminated(P::Error),
}

/// What a transition of the parent enters when it enters a submachine state.
///
/// The engine gives this value to the function `submachine_enter` of the parent.
/// The parent calls the same operation for both cases. The case decides which
/// transition of the child the operation runs.
pub enum Entrance<P: Machine> {
    /// A value of the type `State` that names the submachine state. A target
    /// that names the state has this case, and so has a leaf that a history
    /// restores. The child enters by default, and the configuration of the
    /// child in the value is not used.
    State(P::State),

    /// A value that [`Target::submachine`](crate::Target::submachine) made. It
    /// names the submachine state and, if the target has one, the entry point
    /// of the child to enter through. Without an entry point the child enters
    /// by default.
    Entry(P::SubmachineEntry),
}

/// The result of the entry of a child.
pub enum Entered<P: Machine> {
    /// The child is active, and its leaf is in the variant `state` of the
    /// submachine state. The child can be in a final state of its top region.
    State(P::State),

    /// The initial transition of the child went to the terminate pseudostate.
    /// The root machine ends.
    Terminated,
}

/// The reason why the entry of a child failed.
///
/// The error is in the error type of the parent in each variant.
pub enum EnterFailure<P: Machine> {
    /// The entry behavior of the submachine state, or a behavior of the initial
    /// transition of the child, failed. The child has no configuration. The
    /// failure is a failure of the transition of the parent.
    Execution(P::Error),

    /// A completion function of the child failed. The child is active in the
    /// state that it entered last, and its leaf is in the variant `state`. The
    /// completion event is consumed.
    Completion {
        /// The variant of the submachine state that holds the child.
        state: P::State,

        /// The error that the completion function returned.
        error: P::Error,
    },
}
