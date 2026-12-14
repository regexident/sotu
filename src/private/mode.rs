//! The superstate type of a generated machine, selected by its mode.
//!
//! Library-generic code can name a submachine's superstate only through its
//! mode, because the compiler cannot relate two independently declared
//! associated types: a `Submachine` that declared its own `Superstate` could
//! not be proven equal to the `Superstate` of the mode trait that the machine
//! also implements. Each [`ModeTypes`] implementation defines the type as the
//! projection of the mode trait itself, so that [`SubmachineSuperstate`]
//! normalizes to exactly the type that the mode trait's handlers take. The
//! context needs no such selection, because [`Machine`](crate::Machine)
//! declares it for machines of both modes.

use super::Submachine;

/// Marker for the mode of machines that implement `sotu::blocking`.
pub struct Blocking;

/// Marker for the mode of machines that implement `sotu::awaitable`.
#[cfg(feature = "async")]
pub struct Awaitable;

/// The superstate type of a machine `M` of the mode `Self`.
pub trait ModeTypes<M> {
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
    type Superstate<'sub>
        = <M as crate::blocking::IntoStateMachine>::Superstate<'sub>
    where
        M: 'sub;
}

#[cfg(feature = "async")]
impl<M: crate::awaitable::IntoStateMachine> ModeTypes<M> for Awaitable {
    type Superstate<'sub>
        = <M as crate::awaitable::IntoStateMachine>::Superstate<'sub>
    where
        M: 'sub;
}

/// The context type of the submachine `M`, which is the machine's own
/// [`Machine::Context`](crate::Machine::Context).
pub type SubmachineContext<'ctx, 'data, M> = <M as crate::Machine>::Context<'ctx, 'data>;

/// The superstate type of the submachine `M`, as its mode selects it.
pub type SubmachineSuperstate<'sub, M> =
    <<M as Submachine>::Mode as ModeTypes<M>>::Superstate<'sub>;
