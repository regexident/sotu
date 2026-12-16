use core::ops::{Deref, DerefMut};

use crate::Machine;

/// A submachine that runs in a submachine state of its parent.
///
/// A value of this type is a machine in its own right. It owns the data of the
/// machine `C` and the active leaf of the machine. A parent machine has one
/// field of this type for each submachine state. The field lives as long as the
/// parent, so the data stays in the field while the submachine state is not
/// active.
///
/// The type serves the blocking and the awaitable engine, because the
/// functions of this type run no behavior. A value dereferences to the data
/// `C`. The leaf is not public. Read it with [`Submachine::state`].
///
/// The leaf of the value is `Some` only while the submachine state of the
/// parent is active. A value that left its submachine state through an exit
/// point has no leaf.
pub struct Submachine<C: Machine> {
    /// The data of the machine.
    pub(crate) machine: C,

    /// The active leaf.
    pub(crate) leaf: Option<C::State>,
}

impl<C: Machine> Submachine<C> {
    /// Returns a submachine that holds `machine` and has no active leaf.
    ///
    /// This is an associated function, which means that it is called as
    /// `Submachine::new(machine)` instead of `value.new()`.
    pub fn new(machine: C) -> Self {
        Self {
            machine,
            leaf: None,
        }
    }

    /// Returns a submachine that holds `machine` and has `state` as its active
    /// leaf.
    ///
    /// Use this function to build the field of a parent that resumes in a
    /// submachine state. The function runs no behavior. A parent that resumes
    /// in a submachine state and has a field without a leaf is a logic error:
    /// the submachine then handles no event.
    ///
    /// This is an associated function, which means that it is called as
    /// `Submachine::resume(machine, state)` instead of `value.resume(state)`.
    pub fn resume(machine: C, state: C::State) -> Self {
        Self {
            machine,
            leaf: Some(state),
        }
    }

    /// Returns the active leaf of the submachine, or `None` if it has none.
    ///
    /// A submachine has no leaf before its first entry and after it left
    /// through an exit point.
    pub fn state(&self) -> Option<&C::State> {
        self.leaf.as_ref()
    }

    /// Returns the data of the submachine and drops the leaf.
    pub fn into_inner(self) -> C {
        self.machine
    }
}

impl<C: Machine + Default> Default for Submachine<C> {
    /// Returns [`Submachine::new`] with the default data.
    fn default() -> Self {
        Self::new(C::default())
    }
}

impl<C: Machine> Deref for Submachine<C> {
    type Target = C;

    fn deref(&self) -> &C {
        &self.machine
    }
}

impl<C: Machine> DerefMut for Submachine<C> {
    fn deref_mut(&mut self) -> &mut C {
        &mut self.machine
    }
}

#[cfg(test)]
mod tests;
