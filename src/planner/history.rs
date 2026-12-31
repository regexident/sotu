//! The history of composite states: what a step records when it exits the
//! leaf, and what a history target enters.
//!
//! A composite state that has a history kind owns one slot in the
//! [`HistoryStore`] of the machine. The slot holds a leaf that the machine
//! exited, with its data as the exit behavior left it. All slots that one step
//! records receive the same leaf at the same time, directly after its exit
//! behavior. The store makes a copy for each slot, so a
//! machine needs `Clone` for its state data only where its store does. The
//! functions of this module need no such bound.
//!
//! A history target of the composite state C enters C and then continues as a
//! segment inside C. [`restore`] gives the target of this segment. It is a
//! target like each other, so the driver needs no special entry for the
//! recorded configuration: the entry of the composite states and of the leaf
//! is the entry of an ordinary segment. The one exception is a submachine
//! state that a deep history restores, because its child enters at its record.
//!
//! The functions call no behavior of the machine.

use super::{Region, Resumption, entry_path, exit_path, is_ancestor};
use crate::target::Vertex;
use crate::{CompositeNode, HistoryKind, HistoryStore, Machine, StateKind, StateNode, Target};

// sotu[impl history.record+4]
// sotu[impl state.data+2]
/// Records `leaf` in the slot of each composite state with history that a step
/// records.
///
/// Call it with the active leaf after the exit behavior of the leaf returned,
/// so each slot receives the leaf, with its data, as this behavior left it. The
/// leaf must still exist and every composite state that contains it must still
/// be active. The step records these composite states, innermost first:
///
/// - The composite states that the first segment exits, which are the composite
///   states that contain `leaf` below `boundary`.
/// - Every composite state with history that contains `leaf`, also those above
///   `boundary`, if the entry that follows `target` can end at an exit point.
///   The exit point exits these composite states when the leaf no longer
///   exists, so no later segment can record it. A composite state above
///   `boundary` stays active in the first segment, and a later segment can
///   leave it.
/// - The composite state C if `target` is the history of C and C is
///   `boundary`. C stays active, and the restoration that follows in the same
///   step reads this record, as [`restore`] says. It restores the leaf that the
///   step exited.
///
/// The entry can end at an exit point if it ends at one, or if it can reach a
/// choice, which can pick one. This holds if `target` is an exit point or a
/// choice, or if the initial target or the default history target of a
/// composite state on the way is one. The function follows these targets down
/// the hierarchy. It does not decide which vertex the choice function returns.
/// It therefore also records the composite states if the entry reaches a
/// choice, and it can record a composite state that the step does not exit. For
/// a history target of a composite state that does not contain `leaf`, it
/// follows the record that the slot holds.
///
/// A composite state without history has no slot, so the function does not
/// call the store for it. If no composite state that contains `leaf` has
/// history, the function returns at once and follows no target.
pub(crate) fn record_step<M: Machine>(
    history: &mut M::History,
    leaf: &M::State,
    boundary: Region<M>,
    target: &Vertex<M>,
) {
    // The step records only composite states that contain `leaf`. If none of
    // them has history, nothing records, and the walk below is not needed.
    if !exit_path::<M>(leaf.parent(), None).any(|composite| composite.history().is_some()) {
        return;
    }

    let limit = match can_end_at_exit_point::<M>(target, leaf, history) {
        true => None,
        false => boundary,
    };

    for composite in exit_path::<M>(leaf.parent(), limit) {
        record_in::<M>(history, leaf, composite);
    }

    // With no limit, the loop above recorded the composite state already.
    if let Vertex::History(composite) = target
        && limit == Some(*composite)
    {
        record_in::<M>(history, leaf, *composite);
    }
}

// sotu[impl history.record+4]
// sotu[impl state.data+2]
/// Records `leaf` in the slot of each composite state with history that
/// contains it, for a step that exits every state of the machine.
///
/// A parent that exits its submachine state exits every state of the child.
/// The child records its history as it does for a transition to an exit point,
/// and nothing follows that could reach a choice. Call the function with the
/// leaf after the exit behavior of the leaf returned.
pub(crate) fn record_exit<M: Machine>(history: &mut M::History, leaf: &M::State) {
    for composite in exit_path::<M>(leaf.parent(), None) {
        record_in::<M>(history, leaf, composite);
    }
}

// sotu[impl state.data+2]
/// Returns `true` if a transition to `target` that exits `leaf` keeps the leaf
/// until the next leaf or the end of the transition.
///
/// It does so if the machine has exit points and the entry that follows
/// `target` can end at one, because an exit point needs the leaf as the record.
/// [`record_step`] says when an entry can do this.
pub(crate) fn keeps_leaf<M: Machine>(
    target: &Vertex<M>,
    leaf: &M::State,
    history: &M::History,
) -> bool {
    // A machine that keeps no leaf contains no walk.
    may_keep_leaf::<M>() && can_end_at_exit_point::<M>(target, leaf, history)
}

/// Returns `true` if the machine has exit points. No transition of another
/// machine keeps a leaf.
pub(crate) const fn may_keep_leaf<M: Machine>() -> bool {
    // The option of an uninhabited type has no size.
    size_of::<Option<M::ExitPoint>>() != 0
}

/// What the entry that follows a vertex does next.
enum Entry<M: Machine> {
    /// The entry ends. The flag is `true` if it can end at an exit point: it
    /// ends at one, or it ends at a choice, which can pick one.
    Ends(bool),

    /// The entry enters `composite`, and then runs `target` as a segment inside
    /// it.
    Enters {
        composite: M::CompositeState,
        target: Target<M>,
    },
}

/// Returns `true` if the entry that follows `vertex` can end at an exit point.
///
/// The entry of a composite state runs its initial target as the next segment,
/// and the entry of a history target runs the target that [`restore`] gives.
/// The function follows these targets until the entry ends. Each composite
/// state that the entry enters lies properly inside the one before. A target
/// that breaks this rule, such as an initial target that names its own
/// composite state, is a logic error of the machine. The function takes it as a
/// target that can end at an exit point. Each step of the walk goes deeper in
/// the hierarchy, so the walk always ends, and it needs no buffer.
fn can_end_at_exit_point<M: Machine>(
    vertex: &Vertex<M>,
    leaf: &M::State,
    history: &M::History,
) -> bool {
    let mut entry = follow::<M>(vertex, leaf, history);
    let mut outer: Region<M> = None;

    loop {
        let (composite, target) = match entry {
            Entry::Ends(can_exit) => return can_exit,
            Entry::Enters { composite, target } => (composite, target),
        };

        if outer.is_some()
            && (outer == Some(composite) || !is_ancestor::<M>(Some(composite), outer))
        {
            return true;
        }

        outer = Some(composite);
        entry = follow::<M>(target.vertex(), leaf, history);
    }
}

/// Returns what the entry does after it reached `vertex`.
///
/// A history target gives the entry that [`restore`] gives for the record that
/// it reads. The step records `leaf` in a composite state that contains it
/// before the restoration, so the record of such a composite state is `leaf`.
/// The step does not record another composite state, so its record is the one
/// that the slot holds now.
fn follow<M: Machine>(vertex: &Vertex<M>, leaf: &M::State, history: &M::History) -> Entry<M> {
    match vertex {
        Vertex::Choice(_) | Vertex::Exit(_) => Entry::Ends(true),
        Vertex::State(_) | Vertex::Submachine(_) | Vertex::Terminate => Entry::Ends(false),
        Vertex::Composite(composite) => Entry::Enters {
            composite: *composite,
            target: composite.initial(),
        },
        Vertex::History(composite) => {
            let Some(kind) = composite.history() else {
                return Entry::Enters {
                    composite: *composite,
                    target: composite.initial(),
                };
            };

            // The restoration of `leaf` gives nothing if `composite` does not
            // contain `leaf`.
            let restoration = restoration::<M>(*composite, kind, leaf).or_else(|| {
                let record = history.get(*composite)?;

                restoration::<M>(*composite, kind, record)
            });

            match restoration {
                None | Some(Restoration::Default) => Entry::Enters {
                    composite: *composite,
                    target: default_entry::<M>(*composite),
                },
                Some(Restoration::Substate(substate)) => Entry::Enters {
                    composite: *composite,
                    target: Target::composite(substate),
                },
                Some(Restoration::Leaf) => Entry::Ends(false),
            }
        }
    }
}

/// Records `leaf` in the slot of `composite` if `composite` has history.
fn record_in<M: Machine>(history: &mut M::History, leaf: &M::State, composite: M::CompositeState) {
    if composite.history().is_some() {
        history.record(composite, leaf);
    }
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
// sotu[impl history.after-failure]
// sotu[impl history.record+4]
// sotu[impl state.data+2]
/// Returns the target of the segment that restores the history of `composite`
/// from its record in `history`.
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
/// The slot does not change. If the target is the recorded leaf, it carries a
/// copy of the record, which the store makes. In each other case the store
/// makes no copy. The record therefore stays until a later step records
/// `composite` again, also if the step leaves `composite` before a new leaf is
/// active, or a failure abandons `composite` without an exit. [`record_step`]
/// says which steps record.
///
/// A recorded submachine state is a leaf like any other. For shallow history,
/// the target carries it, and the segment enters the child of the state by
/// default. For deep history, the result is [`Resumption::Child`]. The entry of
/// the submachine state then restores the record of its child, as
/// [`restore_record`] says.
///
/// A composite state without history is a logic error. A debug build asserts
/// it, and a release build runs the initial transition of `composite`. A
/// record of a leaf that `composite` does not contain is a logic error of the
/// store, and the function handles it in the same way. So is a store that gives
/// no copy of a record that it holds.
pub(crate) fn restore<M: Machine>(
    composite: M::CompositeState,
    history: &M::History,
) -> Resumption<M> {
    let Some(kind) = composite.history() else {
        debug_assert!(
            false,
            "a history target needs a composite state that has history"
        );

        return Resumption::Target(composite.initial());
    };

    let Some(record) = history.get(composite) else {
        return Resumption::Target(default_entry::<M>(composite));
    };

    let target = match restoration::<M>(composite, kind, record) {
        Some(Restoration::Default) => default_entry::<M>(composite),
        Some(Restoration::Substate(substate)) => Target::composite(substate),
        Some(Restoration::Leaf) => {
            let Some(leaf) = history.copy(composite) else {
                debug_assert!(false, "a history store copies the record that it holds");

                return Resumption::Target(default_entry::<M>(composite));
            };

            match (kind, leaf.kind()) {
                (HistoryKind::Deep, StateKind::Submachine) => return Resumption::Child(leaf),
                _ => Target::state(leaf),
            }
        }
        None => {
            debug_assert!(
                false,
                "the history of a composite state records a leaf that it contains"
            );

            default_entry::<M>(composite)
        }
    };

    Resumption::Target(target)
}

/// Returns what the transition of a child continues with, if the child enters
/// at `record`, the leaf that the child had when it stopped being active.
///
/// The transition starts in the top region of the child. It enters the
/// composite states that contain the leaf, outermost first, and runs no initial
/// transition. A recorded submachine state restores the record of its own child
/// in the same way. A final state is not restored: its composite state enters
/// by default, and a final state in the top region makes the child enter by
/// default.
pub(crate) fn restore_record<M: Machine>(record: M::State) -> Resumption<M> {
    let target = match (record.kind(), record.parent()) {
        (StateKind::Final, Some(composite)) => Target::composite(composite),
        (StateKind::Final, None) => M::initial(),
        (StateKind::Submachine, _) => return Resumption::Child(record),
        (StateKind::Simple, _) => Target::state(record),
    };

    Resumption::Target(target)
}

/// What the segment of a restoration enters.
enum Restoration<M: Machine> {
    /// The default history target of the composite state, or its initial
    /// target.
    Default,

    /// The given composite state, which the segment enters by default.
    Substate(M::CompositeState),

    /// The recorded leaf, with its data.
    Leaf,
}

/// Returns what the restoration of `composite`, with the history kind `kind`,
/// enters if the record is `leaf`, or `None` if `composite` does not contain
/// `leaf`.
fn restoration<M: Machine>(
    composite: M::CompositeState,
    kind: HistoryKind,
    leaf: &M::State,
) -> Option<Restoration<M>> {
    let region = leaf.parent();
    let inner = region.filter(|_| is_ancestor::<M>(region, Some(composite)))?;

    if inner == composite {
        return Some(match leaf.kind() {
            StateKind::Final => Restoration::Default,
            StateKind::Simple | StateKind::Submachine => Restoration::Leaf,
        });
    }

    Some(match kind {
        HistoryKind::Shallow => match entry_path::<M>(Some(composite), region).next() {
            Some(substate) => Restoration::Substate(substate),
            None => Restoration::Default,
        },
        HistoryKind::Deep => match leaf.kind() {
            StateKind::Final => Restoration::Substate(inner),
            StateKind::Simple | StateKind::Submachine => Restoration::Leaf,
        },
    })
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
