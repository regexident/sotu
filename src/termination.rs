//! Record of how a machine terminated.

/// How a terminated machine was left.
///
/// A machine wrapper that has terminated holds one of these. [`Exited`]
/// records the exit point through which the root machine was left.
/// [`Terminated`] records a termination through the terminate pseudostate,
/// which [`Target::Terminate`](crate::Target::Terminate) reaches and which
/// carries no exit point value.
///
/// With the `serde` feature enabled this type serializes in serde's
/// externally tagged form: `Exited(x)` as `{"Exited": x}` and `Terminated`
/// as `"Terminated"`.
///
/// [`Exited`]: Termination::Exited
/// [`Terminated`]: Termination::Terminated
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Termination<X> {
    /// The root machine was left through the exit point `X`.
    Exited(X),
    /// The root machine terminated without an exit point value.
    Terminated,
}

impl<X> Termination<X> {
    /// Return a reference to the exit point if the machine exited through one.
    ///
    /// Returns `None` for [`Termination::Terminated`].
    ///
    /// # Examples
    ///
    /// ```
    /// use sotu::Termination;
    ///
    /// assert_eq!(Termination::Exited(7u8).exit_point(), Some(&7));
    /// assert_eq!(Termination::<u8>::Terminated.exit_point(), None);
    /// ```
    pub fn exit_point(&self) -> Option<&X> {
        match self {
            Self::Exited(exit_point) => Some(exit_point),
            Self::Terminated => None,
        }
    }

    /// Consume the record and return the exit point if the machine exited through one.
    ///
    /// Returns `None` for [`Termination::Terminated`].
    ///
    /// # Examples
    ///
    /// ```
    /// use sotu::Termination;
    ///
    /// assert_eq!(Termination::Exited(7u8).into_exit_point(), Some(7));
    /// assert_eq!(Termination::<u8>::Terminated.into_exit_point(), None);
    /// ```
    pub fn into_exit_point(self) -> Option<X> {
        match self {
            Self::Exited(exit_point) => Some(exit_point),
            Self::Terminated => None,
        }
    }
}
