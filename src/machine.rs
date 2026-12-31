use crate::Target;
#[cfg(doc)]
use crate::{Never, Submachine};

/// The static description of a state machine.
///
/// A type that implements `Machine` is the context object of a UML state
/// machine. The associated types name the vertices, the data and the
/// functions that the machine uses. A feature that the machine does not use
/// has the type [`Never`] or `()`, so that it costs no code and no data. For
/// example, a machine without composite states uses `Never` as its
/// `CompositeState`, and a machine without history uses `()` as its `History`.
///
/// The engines in this crate add the behavior of the machine on top of this
/// description. A hand-written machine implements this trait and the traits
/// [`StateNode`], [`CompositeNode`] and [`HistoryStore`] for its types.
pub trait Machine: Sized {
    /// The active leaf of the machine, with the data of the state.
    ///
    /// A value of this type has one variant for each simple state, each final
    /// state and each submachine state.
    type State: StateNode<Self>;

    /// The composite states of the machine, without data.
    ///
    /// Use [`Never`] if the machine has no composite state.
    type CompositeState: CompositeNode<Self>;

    /// The choice pseudostates of the machine.
    type Choice;

    /// The submachine states of the machine, each with the entry point to
    /// enter it through.
    type SubmachineEntry;

    /// The store that records the history of the composite states.
    ///
    /// Use `()` if the machine has no history.
    type History: HistoryStore<Self>;

    /// The events that the machine handles.
    type Event;

    /// The data that the functions of the machine receive when they run.
    type Context<'ctx, 'data: 'ctx>;

    /// The effects that transitions of the machine can carry.
    type Effect;

    /// The error that the functions of the machine can return.
    ///
    /// Use [`Never`] if no function of the machine can fail.
    type Error;

    /// The entry points of the machine, for use when a parent enters the
    /// machine as a submachine.
    type EntryPoint;

    // uml[impl sm.meta.machine-connection-point-kinds]
    /// The exit points of the machine, for use when a parent continues from
    /// the machine as a submachine.
    type ExitPoint;

    /// Returns the target of the initial transition of the machine.
    fn initial() -> Target<Self>;

    /// Returns the target that a parent enters the machine at when it uses
    /// `entry_point`.
    ///
    /// A machine without a specific entry for `entry_point` returns the same
    /// target as [`Machine::initial`].
    fn entry_point(entry_point: Self::EntryPoint) -> Target<Self>;

    /// Returns the composite state that contains `choice`, or `None` if the
    /// choice is in the top region.
    fn choice_parent(choice: &Self::Choice) -> Option<Self::CompositeState>;

    /// Returns the composite state that contains the submachine state that
    /// `entry` names, or `None` if the submachine state is in the top region.
    ///
    /// The engine calls the function for a target made with
    /// [`Target::submachine`], to find the region that the target belongs to.
    /// The default answer is `None`. A machine that has a submachine state in a
    /// composite state has to give the composite state.
    fn submachine_parent(entry: &Self::SubmachineEntry) -> Option<Self::CompositeState> {
        let _ = entry;

        None
    }

    /// Discards the child of the submachine state `state`, without running a
    /// behavior.
    ///
    /// The engine and [`Submachine::discard`] call this function if a machine
    /// drops its active leaf without the exit behaviors, and the leaf is a
    /// submachine state. At the end of a run, the engine also calls it for a
    /// submachine state that a transition exited and still holds. The function
    /// calls [`Submachine::discard`] on the field of `state`. A discard drops
    /// the configuration or the record of the child and keeps its history.
    ///
    /// There are two exceptions. If the run goes on, a submachine state that a
    /// transition exited and still holds drops without a call of this function,
    /// so that the record of the child stays. If the `submachine_exit` function
    /// of the machine fails, the engine also drops the leaf without a call, and
    /// it does not change the field. A `submachine_exit` function that fails
    /// before it exits the child therefore leaves the child active.
    ///
    /// A machine without submachine states uses the default function, which the
    /// engine never calls. A debug build asserts if the engine calls it. A
    /// release build does nothing.
    fn discard_submachine(&mut self, state: &Self::State) {
        let _ = state;

        debug_assert!(
            false,
            "a machine with submachine states needs the function `discard_submachine`"
        );
    }

    /// Resets each submachine field of the machine.
    ///
    /// The engine calls the function at the end of each run of a root machine,
    /// and before the initial transition of `init`. The function calls
    /// [`Submachine::reset`] on each field of the type
    /// [`Submachine`], also on a field whose submachine state is not active. A
    /// reset drops the configuration, the record and the history of the child,
    /// and in turn those of its own submachine fields. It drops the data of the
    /// leaves of a chain of active children innermost first.
    ///
    /// The default function does nothing. A hand-written machine with
    /// submachine states has to write this function. The engine cannot detect
    /// that the function is missing. If it is missing, a child keeps its
    /// configuration, its record and its history after the run ends.
    fn reset_submachines(&mut self) {}
}

/// The kind of a state that is a leaf of the machine.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub enum StateKind {
    /// A simple state.
    Simple,
    // sotu[impl am.final-state]
    /// A final state.
    Final,
    /// A submachine state.
    Submachine,
}

/// The kind of history that a composite state records.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub enum HistoryKind {
    /// The history restores the direct substate that was active.
    Shallow,
    /// The history restores the whole configuration below the composite state.
    Deep,
}

/// The structure of the leaf states of a machine.
///
/// The type [`Machine::State`] implements this trait. The composite states
/// that contain a leaf follow from the leaf.
pub trait StateNode<M: Machine>: Sized {
    /// Returns the innermost composite state that contains this state, or
    /// `None` if the state is in the top region.
    fn parent(&self) -> Option<M::CompositeState>;

    /// Returns the kind of this state.
    fn kind(&self) -> StateKind;
}

/// The structure of the composite states of a machine.
///
/// The type [`Machine::CompositeState`] implements this trait. The type
/// [`Never`] implements it for a machine without composite states.
pub trait CompositeNode<M: Machine>: Copy + PartialEq {
    /// Returns the innermost composite state that properly contains this
    /// state, or `None` if the state is in the top region.
    fn parent(self) -> Option<Self>;

    /// Returns the target of the initial transition of this state.
    ///
    /// The target is inside this state.
    fn initial(self) -> Target<M>;

    // sotu[impl history.kind]
    /// Returns the kind of history that this state records, or `None` if it
    /// records no history.
    fn history(self) -> Option<HistoryKind>;

    /// Returns the default history target of this state, or `None` if it has
    /// none.
    ///
    /// The machine enters the default history target if the history of this
    /// state has no record, or if the record is a final state that is directly
    /// in this state. If this state has no default history target, the machine
    /// runs the initial transition of this state.
    fn history_default(self) -> Option<Target<M>>;
}

/// The storage for the recorded history of the composite states of a machine.
///
/// The type [`Machine::History`] implements this trait. The type `()`
/// implements it as a store without slots, for a machine without history.
/// A new store, from [`Default::default`], is empty.
///
/// Only [`HistoryStore::record`] changes a record. A restore reads it, and the
/// record stays until the next one replaces it. The end of a run replaces the
/// store with a new one.
pub trait HistoryStore<M: Machine>: Default {
    /// Records `state` as the leaf of the history of `composite`.
    ///
    /// The engine gives a leaf that the current step exited, with its data as
    /// the exit behavior of the leaf left it. The record replaces the older one.
    ///
    /// A store with no slot for `composite` ignores the call.
    fn record(&mut self, composite: M::CompositeState, state: &M::State);

    /// Returns the leaf that the store recorded for `composite`, or `None` if
    /// the store holds none.
    ///
    /// The engine reads the record to decide what a restore enters, and if a
    /// transition can end at an exit point or at a choice.
    fn get(&self, composite: M::CompositeState) -> Option<&M::State>;

    /// Returns a copy of the leaf that the store recorded for `composite`, or
    /// `None` if the store holds none. The record stays in the store.
    ///
    /// The engine calls the function only when a restore enters the recorded
    /// leaf.
    fn copy(&self, composite: M::CompositeState) -> Option<M::State>;
}

impl<M: Machine> HistoryStore<M> for () {
    fn record(&mut self, _composite: M::CompositeState, _state: &M::State) {}

    fn get(&self, _composite: M::CompositeState) -> Option<&M::State> {
        None
    }

    fn copy(&self, _composite: M::CompositeState) -> Option<M::State> {
        None
    }
}

#[cfg(test)]
mod tests;
