//! The history of composite states: what a step records when its leaf has
//! exited, and what a history target enters.
//!
//! A composite state that has a history kind owns one slot in the
//! [`HistoryStore`] of the machine. The slot holds the leaf that was active
//! when a step began, with its data as the exit behavior of the leaf left it.
//! All slots that one step records receive the same leaf, because the leaf is
//! the active leaf of the configuration before the step. The store makes a copy for each slot, so a
//! machine needs `Clone` for its state data only where its store does. The
//! functions of this module need no such bound.
//!
//! A history target of the composite state C enters C and then continues as a
//! segment inside C. [`restore`] gives the target of this segment. It is a
//! target like each other, so the driver needs no special entry for the
//! recorded configuration: the entry of the composite states and of the leaf
//! is the entry of an ordinary segment.
//!
//! The functions call no behavior of the machine.

use super::{Region, entry_path, exit_path, is_ancestor};
use crate::target::Vertex;
use crate::{CompositeNode, HistoryKind, HistoryStore, Machine, StateKind, StateNode, Target};

// sotu[impl state.data]
/// Records `leaf` in the slot of each composite state with history that a step
/// records.
///
/// Call it with the active leaf when its exit behavior has returned, and before
/// the engine drops it. Each slot receives the leaf with its data as the exit
/// behavior left it. The step records these composite states, innermost first:
///
/// - The composite states that the first segment exits, which are the composite
///   states that contain `leaf` below `boundary`.
/// - If `target` is a choice, every composite state with history that contains
///   `leaf`, also those above `boundary`. The choice function runs after the
///   exits of the first segment, when the leaf no longer exists, so the later
///   segments cannot record it. A composite state that the later segments do
///   not leave records too.
///
/// A composite state without history has no slot, so the function does not
/// call the store for it.
pub(crate) fn record_step<M: Machine>(
    history: &mut M::History,
    leaf: &M::State,
    boundary: Region<M>,
    target: &Vertex<M>,
) {
    let limit = match target {
        Vertex::Choice(_) => None,
        _ => boundary,
    };

    for composite in exit_path::<M>(leaf.parent(), limit) {
        record_in::<M>(history, leaf, composite);
    }
}

/// Records `leaf` in the slot of `composite` if `composite` has history.
fn record_in<M: Machine>(history: &mut M::History, leaf: &M::State, composite: M::CompositeState) {
    if composite.history().is_some() {
        history.record(composite, leaf);
    }
}

/// Returns `true` if the engine must keep the exited leaf until the transition
/// has left the composite states of a choice.
///
/// A segment that goes to a choice is not complete when it exits the states
/// below `boundary`. The target that the choice function returns can leave the
/// composite states that contain `boundary` too. The engine keeps the leaf
/// while this can happen, so the data of the leaf lives until the choice has
/// left its composite states.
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

// uml[impl sm.pseudo.history-purpose]
// uml[impl sm.pseudo.history-kinds]
// uml[impl sm.pseudo.deep-history-restores]
// uml[impl sm.pseudo.deep-history-variable]
// uml[impl sm.pseudo.shallow-history-restores]
// uml[impl sm.pseudo.shallow-history-variable]
// uml[impl sm.pseudo.default-history-transition]
// uml[impl sm.pseudo.default-shallow-history]
// uml[impl sm.pseudo.default-entry-fallback]
// uml[impl sm.entry.shallow-history-entry]
// uml[impl sm.entry.deep-history-entry]
// sotu[impl am.default-history]
// sotu[impl state.data]
/// Returns the target of the segment that restores the history of `composite`,
/// and removes the record of `composite` from `history`.
///
/// The driver has entered `composite` when it calls the function, and it runs
/// the returned target as a segment from inside `composite`. The target is:
///
/// - The default history target of `composite`, if it has one, or else the
///   initial target of `composite`. This is the case if the slot is empty, and
///   if the recorded leaf is a final state that is directly in `composite`.
/// - For shallow history, the recorded leaf if it is directly in `composite`.
///   The target then carries the data of the record. If the leaf is deeper, the
///   target is the composite state directly below `composite` on the way to
///   the leaf. The segment enters it by default, so its initial transition
///   runs and the record of the levels below it is not used.
/// - For deep history, the recorded leaf with its data. The segment enters the
///   composite states between `composite` and the leaf, outermost first, and
///   runs no initial transition. If the recorded leaf is a final state, the
///   target is its composite state instead. The segment enters it by default,
///   so its initial transition runs.
///
/// The record leaves the slot. Nothing records in the slot again until a later
/// step records it, which is a step that exits `composite` or a step to a
/// choice while `composite` is active. A transition to the history of
/// `composite` in any other step finds the slot empty.
///
/// A recorded submachine state counts as a direct substate that the segment
/// enters by default.
///
/// A composite state without history is a logic error. A debug build asserts
/// it, and a release build runs the initial transition of `composite`. A
/// record of a leaf that `composite` does not contain is a logic error of the
/// store, and the function handles it in the same way.
pub(crate) fn restore<M: Machine>(
    composite: M::CompositeState,
    history: &mut M::History,
) -> Target<M> {
    let Some(kind) = composite.history() else {
        debug_assert!(
            false,
            "a history target needs a composite state that has history"
        );

        return composite.initial();
    };

    let Some(leaf) = history.take(composite) else {
        return default_entry::<M>(composite);
    };
    let region = leaf.parent();

    let Some(inner) = region.filter(|_| is_ancestor::<M>(region, Some(composite))) else {
        debug_assert!(
            false,
            "the history of a composite state records a leaf that it contains"
        );

        return default_entry::<M>(composite);
    };

    if inner == composite {
        return match leaf.kind() {
            StateKind::Final => default_entry::<M>(composite),
            StateKind::Simple | StateKind::Submachine => Target::state(leaf),
        };
    }

    match kind {
        HistoryKind::Shallow => match entry_path::<M>(Some(composite), region).next() {
            Some(substate) => Target::composite(substate),
            None => default_entry::<M>(composite),
        },
        HistoryKind::Deep => match leaf.kind() {
            StateKind::Final => Target::composite(inner),
            StateKind::Simple | StateKind::Submachine => Target::state(leaf),
        },
    }
}

/// Returns the target that a history target of `composite` takes if there is
/// nothing to restore.
fn default_entry<M: Machine>(composite: M::CompositeState) -> Target<M> {
    match composite.history_default() {
        Some(target) => target,
        None => composite.initial(),
    }
}

#[cfg(test)]
mod tests;
