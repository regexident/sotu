//! The functions that exit the active states of a machine.
//!
//! A transition and the exit of a submachine state use these functions. They
//! remove the leaf after the exit behavior of the leaf returned. If the
//! transition can end at an exit point or go on to a choice, the leaf stays in
//! the slot, but it is not active. See [`exit_below`].

use crate::awaitable::Behavior;
use crate::child::abandon_kept;
use crate::planner::{
    Region, continuation_boundary, exit_path, keeps_leaf, record_exit, record_step,
};
use crate::target::Vertex;
use crate::{StateKind, StateNode, Target};

// uml[impl sm.entry.exit-point-behavior-sequence]
/// Exits what the transition from the active submachine state to `target` exits,
/// after the child left through an exit point, and returns the boundary of the
/// segment that runs the transition.
///
/// The transition exits the submachine state and the composite states below the
/// boundary that [`continuation_boundary`] gives, as [`exit_below`] does.
pub(super) async fn exit_for_continuation<M: Behavior>(
    machine: &mut M,
    leaf: &mut Option<M::State>,
    history: &mut M::History,
    target: &Target<M>,
    context: &mut M::Context<'_, '_>,
) -> Result<Region<M>, M::Error> {
    let boundary = continuation_boundary::<M>(leaf, target);

    exit_below(machine, leaf, history, boundary, target.vertex(), context).await?;

    Ok(boundary)
}

// uml[impl sm.trans.external-group-transition]
// sotu[impl history.record+2]
/// Exits the active leaf and then the composite states below `boundary`,
/// innermost first.
///
/// A final state has no exit behavior. The function removes the leaf after
/// its exit behavior returned, so the data of the leaf is alive during the
/// exit behavior. The removal drops the data of the leaf before the exit of
/// the composite states and before the effect of the transition. A machine
/// without a leaf has nothing to exit.
///
/// If [`keeps_leaf`] says that the transition keeps the leaf, the function does
/// not remove it. The leaf stays in `leaf` and is not active. [`enter_segment`]
/// drops it. If the exit behavior of a composite state fails, the function drops
/// the kept leaf at once. The drop discards no submachine, so the record of a
/// submachine stays.
///
/// [`enter_segment`]: super::enter_segment
///
/// Before the exit behavior of the leaf runs, the function records the leaf in
/// the history of the composite states that [`record_step`] names. The record
/// holds the data as it was when the transition began. A failing exit behavior
/// does not undo the records.
pub(super) async fn exit_below<M: Behavior>(
    machine: &mut M,
    leaf: &mut Option<M::State>,
    history: &mut M::History,
    boundary: Region<M>,
    target: &Vertex<M>,
    context: &mut M::Context<'_, '_>,
) -> Result<(), M::Error> {
    let Some(state) = leaf.as_ref() else {
        return Ok(());
    };
    record_step::<M>(history, state, boundary, target);

    // The read of the region follows the record, because this order gives a
    // machine smaller code.
    let active = state.parent();
    let keeps = keeps_leaf::<M>(target, state);

    exit_leaf(machine, leaf, context).await?;

    // The data of a leaf that the transition does not keep drops before the
    // composite states exit.
    if !keeps {
        *leaf = None;
    }

    abandon_kept::<M, _, _>(
        exit_composites(machine, active, boundary, context).await,
        leaf,
    )
}

/// Exits every active state of the machine, innermost first.
///
/// A parent calls the function for the child of a submachine state that it
/// leaves. The function records the leaf in the history of each composite
/// state with history that contains it, as [`record_exit`] says, and then exits
/// the leaf and each composite state that contains it, as [`exit_below`] does
/// for a boundary that is the top region. A machine without a leaf has nothing
/// to exit.
///
/// The function returns the leaf that it exited, with the data of the leaf, so
/// that the parent can keep it as a record. If the exit behavior of a composite
/// state fails, the leaf drops.
pub(crate) async fn exit_all<M: Behavior>(
    machine: &mut M,
    leaf: &mut Option<M::State>,
    history: &mut M::History,
    context: &mut M::Context<'_, '_>,
) -> Result<Option<M::State>, M::Error> {
    let Some(state) = leaf.as_ref() else {
        return Ok(None);
    };
    let active = state.parent();

    record_exit::<M>(history, state);

    exit_leaf(machine, leaf, context).await?;

    let exited = leaf.take();

    exit_composites(machine, active, None, context).await?;

    Ok(exited)
}

// uml[impl sm.entry.state-exit-behavior]
// uml[impl sm.entry.exit-behavior-last]
// uml[impl sm.entry.composite-exit-order]
// uml[impl sm.meta.final-state-no-exit-behavior]
// uml[impl sm.entry.left-after-exit-behavior]
// sotu[impl state.data+1]
/// Runs the exit behavior of the active leaf, after the history recorded it.
/// The function removes the leaf only if the behavior fails.
///
/// The exit of a submachine state is [`Behavior::submachine_exit`], which exits
/// the child first.
async fn exit_leaf<M: Behavior>(
    machine: &mut M,
    leaf: &mut Option<M::State>,
    context: &mut M::Context<'_, '_>,
) -> Result<(), M::Error> {
    let Some(state) = leaf.as_mut() else {
        return Ok(());
    };

    let result = match state.kind() {
        StateKind::Simple => machine.state_exit(state, context).await,
        StateKind::Submachine => machine.submachine_exit(state, context).await,
        StateKind::Final => Ok(()),
    };

    // The leaf drops at once, before the target that the step did not enter.
    // The drop is without `discard_submachine`, so that a submachine whose
    // child exited before the failure keeps the record of the child.
    if result.is_err() {
        *leaf = None;
    }

    result
}

/// Exits the composite states from the region `active` up to `boundary`,
/// innermost first.
async fn exit_composites<M: Behavior>(
    machine: &mut M,
    active: Region<M>,
    boundary: Region<M>,
    context: &mut M::Context<'_, '_>,
) -> Result<(), M::Error> {
    for composite in exit_path::<M>(active, boundary) {
        machine.composite_exit(composite, context).await?;
    }

    Ok(())
}
