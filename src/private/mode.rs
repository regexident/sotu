//! The context and superstate types of a generated machine, selected by its
//! mode.
//!
//! Library-generic code can name a submachine's context and superstate only
//! through its mode, because the compiler cannot relate two independently
//! declared associated types: a `Submachine` that declared its own `Context`
//! could not be proven equal to the `Context` of the mode trait that the
//! machine also implements. Each [`ModeTypes`] implementation defines the types
//! as the projections of the mode trait itself, so that
//! [`SubmachineContext`] and [`SubmachineSuperstate`] normalize to exactly the
//! types that the mode trait's handlers take.

use super::Submachine;

/// Marker for the mode of machines that implement `sotu::blocking`.
pub struct Blocking;

/// Marker for the mode of machines that implement `sotu::awaitable`.
#[cfg(feature = "async")]
pub struct Awaitable;

/// The context and superstate types of a machine `M` of the mode `Self`.
pub trait ModeTypes<M> {
    /// The context handed to every handler, entry action and exit action.
    type Context<'ctx, 'data: 'ctx>;

    /// The superstates of the machine, borrowing local storage from the active
    /// leaf state for `'sub`.
    ///
    /// The bound `M: 'sub` covers every parameter the state type can mention,
    /// because every parameter of an implementation appears in `M`.
    type Superstate<'sub>
    where
        M: 'sub;
}

impl<M: crate::blocking::IntoStateMachine> ModeTypes<M> for Blocking {
    type Context<'ctx, 'data: 'ctx> =
        <M as crate::blocking::IntoStateMachine>::Context<'ctx, 'data>;

    type Superstate<'sub>
        = <M as crate::blocking::IntoStateMachine>::Superstate<'sub>
    where
        M: 'sub;
}

#[cfg(feature = "async")]
impl<M: crate::awaitable::IntoStateMachine> ModeTypes<M> for Awaitable {
    type Context<'ctx, 'data: 'ctx> =
        <M as crate::awaitable::IntoStateMachine>::Context<'ctx, 'data>;

    type Superstate<'sub>
        = <M as crate::awaitable::IntoStateMachine>::Superstate<'sub>
    where
        M: 'sub;
}

/// The context type of the submachine `M`, as its mode selects it.
pub type SubmachineContext<'ctx, 'data, M> =
    <<M as Submachine>::Mode as ModeTypes<M>>::Context<'ctx, 'data>;

/// The superstate type of the submachine `M`, as its mode selects it.
pub type SubmachineSuperstate<'sub, M> =
    <<M as Submachine>::Mode as ModeTypes<M>>::Superstate<'sub>;
