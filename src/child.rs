use core::fmt;
use core::ops::{Deref, DerefMut};

use crate::planner::may_keep_leaf;
use crate::{Machine, StateKind, StateNode, Target};

/// A submachine that runs in a submachine state of its parent.
///
/// A value of this type is a machine in its own right. It owns the data of the
/// machine `C`, the active leaf of the machine, and the history of its
/// composite states. A parent machine has one field of this type for each
/// submachine state. The field lives as long as the parent, so the data stays
/// in the field while the submachine state is not active.
///
/// The type serves the blocking and the awaitable engine, because the
/// functions of this type run no behavior. A value dereferences to the data
/// `C`. The leaf and the history are not public. Read the leaf with
/// [`Submachine::state`].
///
/// The value has an active leaf only while the submachine state of the parent
/// is active. A value that left its submachine state through an exit point has
/// no active leaf.
///
/// A value can also hold a record. A record is a leaf that is not active, with
/// the data of the leaf. The parent keeps one when it exits the submachine
/// state, and when a transition of the machine goes to an exit point.
/// [`restore`](crate::submachine::blocking::restore) enters the machine at this
/// leaf and takes the record. Each other entry, a discard, a reset and the end
/// of the run drop it. [`Submachine::state`] does not return it.
///
/// # Examples
///
/// ```
/// use sotu::prelude::*;
/// use sotu::{StateKind, StateNode, Submachine};
///
/// // A machine with one state and no behavior.
/// struct Lamp;
///
/// #[derive(Eq, PartialEq, Debug)]
/// enum Light {
///     On,
/// }
///
/// # impl Machine for Lamp {
/// #     type State = Light;
/// #     type CompositeState = Never;
/// #     type Choice = Never;
/// #     type SubmachineEntry = Never;
/// #     type History = ();
/// #     type Event = ();
/// #     type Context<'ctx, 'data: 'ctx> = ();
/// #     type Effect = Never;
/// #     type Error = Never;
/// #     type EntryPoint = Never;
/// #     type ExitPoint = Never;
/// #
/// #     fn initial() -> Target<Self> {
/// #         Target::state(Light::On)
/// #     }
/// #
/// #     fn entry_point(entry_point: Never) -> Target<Self> {
/// #         match entry_point {}
/// #     }
/// #
/// #     fn choice_parent(choice: &Never) -> Option<Never> {
/// #         match *choice {}
/// #     }
/// # }
/// #
/// # impl StateNode<Lamp> for Light {
/// #     fn parent(&self) -> Option<Never> {
/// #         None
/// #     }
/// #
/// #     fn kind(&self) -> StateKind {
/// #         StateKind::Simple
/// #     }
/// # }
/// let lamp = Submachine::new(Lamp);
/// assert_eq!(lamp.state(), None);
///
/// let mut lamp = Submachine::resume(Lamp, Light::On);
/// assert_eq!(lamp.state(), Some(&Light::On));
///
/// lamp.discard();
/// assert_eq!(lamp.state(), None);
/// ```
pub struct Submachine<C: Machine> {
    /// The data of the machine.
    pub(crate) machine: C,

    /// The active leaf, or the record. The operations of a parent borrow it
    /// together with `machine` and `history`, which are separate fields for
    /// this reason.
    pub(crate) leaf: Option<C::State>,

    /// `true` if `leaf` is a record and not an active leaf.
    pub(crate) recorded: bool,

    /// The leaves that the steps recorded for the composite states of the
    /// machine.
    pub(crate) history: C::History,
}

/// Drops `leaf` without a behavior.
///
/// If the leaf is a submachine state, the function first calls
/// [`Machine::discard_submachine`] on `machine`, so that the leaf of the
/// submachine drops before the leaf of `machine`. A machine calls this function
/// at each place where it drops its leaf without the exit behaviors.
pub(crate) fn discard_leaf<M: Machine>(machine: &mut M, leaf: &mut Option<M::State>) {
    if let Some(state) = leaf.as_ref()
        && state.kind() == StateKind::Submachine
    {
        machine.discard_submachine(state);
    }

    *leaf = None;
}

// MARK: Kept leaf

// A transition that can still end at an exit point leaves the leaf that it
// exited in the slot until it enters the next leaf. A submachine state in that
// slot has exited already, so `discard_leaf` must not receive it while the run
// goes on: its field holds the record of the submachine, and
// `discard_submachine` would drop the record.
//
// If a step fails, the kept leaf drops at once. It then drops after the active
// configuration that the step left and before the target that the step did not
// enter. If a step ends the machine, the kept leaf stays, and the end of the run
// drops it with `discard_leaf`, which also drops the record of a submachine.

/// Returns `result` of a function that ran while `leaf` held no active leaf.
///
/// If the result is an error, the function first drops the kept leaf, so that
/// the recovery does not discard its submachine. `result` is the first
/// parameter, so that a caller does not borrow `leaf` while it awaits the
/// function.
pub(crate) fn abandon_kept<M: Machine, T, E>(
    result: Result<T, E>,
    leaf: &mut Option<M::State>,
) -> Result<T, E> {
    if result.is_err() {
        *leaf = None;
    }

    result
}

/// Returns `target`, which a choice or a history target gave. If the machine
/// can keep a leaf, the function also sets `given` to `false`.
///
/// A segment reaches the terminate pseudostate with a kept leaf only after a
/// choice. The transition keeps a leaf only if its entry can end at an exit
/// point. The entry follows initial targets, default history targets and
/// records, and only a choice can lead it to another end. While `given` is
/// `true`, the leaf at terminate is active, because a direct transition to
/// terminate exits no state. After a history target without a choice, a
/// terminate has no leaf, so the value of `given` has no effect there. The call
/// at a history target keeps the code small. A machine that keeps no leaf needs
/// no difference here.
pub(crate) fn inner_target<M: Machine>(given: &mut bool, target: Target<M>) -> Target<M> {
    if may_keep_leaf::<M>() {
        *given = false;
    }

    target
}

impl<C: Machine> Submachine<C> {
    /// Returns a submachine that holds `machine`, has no active leaf, and has
    /// an empty history.
    ///
    /// This is an associated function, which means that it is called as
    /// `Submachine::new(machine)` instead of `value.new()`.
    pub fn new(machine: C) -> Self {
        Self {
            machine,
            leaf: None,
            recorded: false,
            history: C::History::default(),
        }
    }

    /// Returns a submachine that holds `machine`, has `state` as its active
    /// leaf, and has an empty history.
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
            recorded: false,
            history: C::History::default(),
        }
    }

    /// Returns the active leaf of the submachine, or `None` if it has none.
    ///
    /// A submachine has no active leaf before its first entry, after its parent
    /// exited it, after it left through an exit point, after the end of the run
    /// of the root machine, after [`Submachine::discard`] or
    /// [`Submachine::reset`], and after a failure that dropped the
    /// configuration. A record is not an active leaf.
    pub fn state(&self) -> Option<&C::State> {
        match self.recorded {
            true => None,
            false => self.leaf.as_ref(),
        }
    }

    /// Returns the data of the submachine and drops the active leaf or the
    /// record, and the history.
    pub fn into_inner(self) -> C {
        self.machine
    }

    /// Drops the active leaf or the record without a behavior, and keeps the
    /// history.
    ///
    /// If the active leaf is a submachine state, the function first calls
    /// [`Machine::discard_submachine`] on the data. The data of the leaf of the
    /// submachine of that state then drops before the data of the leaf of this
    /// submachine, so the leaves drop innermost first. A record that is a
    /// submachine state drops alone, because the record of its submachine lives
    /// until the next entry of that submachine state or the end of the run. The
    /// function does nothing if the submachine has no leaf and no record.
    pub fn discard(&mut self) {
        if self.recorded {
            self.recorded = false;
            self.leaf = None;
        } else {
            discard_leaf(&mut self.machine, &mut self.leaf);
        }
    }

    /// Returns `true` if the field holds a record.
    pub(crate) fn is_recorded(&self) -> bool {
        self.recorded
    }

    /// Keeps `leaf`, which an exit removed from the machine, as the record.
    /// The field holds no record if `leaf` is `None`.
    pub(crate) fn record(&mut self, leaf: Option<C::State>) {
        self.recorded = leaf.is_some();
        self.leaf = leaf;
    }

    /// Keeps the leaf that a transition of the machine to an exit point left
    /// in the field as the record. The field holds no record if the transition
    /// exited no leaf.
    pub(crate) fn keep_as_record(&mut self) {
        self.recorded = self.leaf.is_some();
    }

    /// Removes the record and returns it. If the field holds no record, the
    /// function discards the configuration and returns `None`.
    pub(crate) fn take_record(&mut self) -> Option<C::State> {
        if self.recorded {
            self.recorded = false;

            return self.leaf.take();
        }

        self.discard();

        None
    }

    /// Drops the active leaf or the record, and the history, without a
    /// behavior.
    ///
    /// The function drops the leaf in the same way as [`Submachine::discard`],
    /// so the leaves of a chain of active submachines drop innermost first. It
    /// then calls [`Machine::reset_submachines`] on the data, so that each
    /// submachine field of the data resets, also those whose submachine state
    /// is not active.
    pub fn reset(&mut self) {
        self.discard();
        self.history = C::History::default();
        self.machine.reset_submachines();
    }
}

impl<C: Machine + Default> Default for Submachine<C> {
    /// Returns [`Submachine::new`] with the default data.
    fn default() -> Self {
        Self::new(C::default())
    }
}

impl<C> fmt::Debug for Submachine<C>
where
    C: Machine + fmt::Debug,
    C::State: fmt::Debug,
    C::History: fmt::Debug,
{
    /// Formats the data, the active leaf, and the history of the submachine,
    /// in the fields `machine`, `leaf` and `history`.
    ///
    /// The data of the child holds the fields of the submachines of the child.
    /// The output of a nested submachine appears inside the output of its
    /// parent for this reason.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Submachine")
            .field("machine", &self.machine)
            .field("leaf", &self.state())
            .field("history", &self.history)
            .finish()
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
