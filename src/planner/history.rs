//! The history of composite states: what a segment records when it exits them.
//!
//! A composite state that has a history kind owns one slot in the
//! [`HistoryStore`] of the machine. The slot holds the leaf that was active
//! when the composite state was exited. All slots on the exit path of one
//! segment receive the same leaf, because the leaf is the active leaf of the
//! configuration before the exit. The store makes a copy for each slot, so a
//! machine needs `Clone` for its state data only where its store does. The
//! functions of this module need no such bound.
//!
//! The functions call no behavior of the machine.

use super::{Region, exit_path, is_ancestor};
use crate::target::Vertex;
use crate::{CompositeNode, HistoryStore, Machine, StateNode};

// sotu[impl state.data]
/// Records `leaf` in the slot of each composite state with history that a
/// segment exits below `boundary`.
///
/// Call it with the active leaf when its exit behavior has returned, and
/// before the engine drops it. The segment then exits the composite states of
/// the exit path, innermost first, so each of them records the leaf that was
/// active when the transition began. A composite state without history has no
/// slot, so the function does not call the store for it.
pub(crate) fn record_exit<M: Machine>(
    history: &mut M::History,
    leaf: &M::State,
    boundary: Region<M>,
) {
    for composite in exit_path::<M>(leaf.parent(), boundary) {
        if composite.history().is_some() {
            history.record(composite, leaf);
        }
    }
}

/// Returns `true` if the engine must keep the exited leaf until the transition
/// has left the composite states of a choice.
///
/// A segment that goes to a choice is not complete when it exits the states
/// below `boundary`. The target that the choice function returns can leave the
/// composite states that contain `boundary` too, and each of them that has
/// history must then record the leaf that was active when the transition
/// began. The engine drops the leaf at the end of the choice, and the
/// function [`record_departed`] reads it until then.
///
/// The function returns `false` for each other vertex, and for a choice that
/// has no composite state with history above `boundary`. The engine then drops
/// the leaf right after its exit behavior.
pub(crate) fn retains_leaf<M: Machine>(boundary: Region<M>, target: &Vertex<M>) -> bool {
    if !matches!(target, Vertex::Choice(_)) {
        return false;
    }

    let mut region = boundary;

    while let Some(composite) = region {
        if composite.history().is_some() {
            return true;
        }

        region = composite.parent();
    }

    false
}

/// Records `leaf` in the slot of `composite` if `composite` has history and
/// contains `leaf`.
///
/// The engine calls it for each composite state that a choice exits, with the
/// leaf that [`retains_leaf`] kept. A composite state that the transition
/// entered after the first exit does not contain the leaf. It was not active
/// with the leaf in it, so its slot stays as it is.
pub(crate) fn record_departed<M: Machine>(
    history: &mut M::History,
    leaf: &M::State,
    composite: M::CompositeState,
) {
    if composite.history().is_some() && is_ancestor::<M>(leaf.parent(), Some(composite)) {
        history.record(composite, leaf);
    }
}

#[cfg(test)]
mod tests;
