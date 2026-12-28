//! The functions that exit the active states of a machine.
//!
//! A transition and the exit of a submachine state use these functions. Each
//! function removes the leaf after the exit behavior of the leaf returned.

use crate::awaitable::Behavior;
use crate::planner::{Region, exit_path, record_exit, record_step};
use crate::target::Vertex;
use crate::{StateKind, StateNode};

/// Runs [`Behavior::submachine_exit`] for the active leaf, which is a submachine
/// state.
///
/// The leaf stays in place while the child exits. A machine without a leaf here
/// is a logic error that a debug build asserts. A release build runs no
/// behavior.
pub(super) async fn exit_submachine<M: Behavior>(
    machine: &mut M,
    leaf: &Option<M::State>,
    context: &mut M::Context<'_, '_>,
) -> Result<(), M::Error> {
    let Some(state) = leaf.as_ref() else {
        debug_assert!(false, "the exit of a submachine state needs its leaf");

        return Ok(());
    };

    machine.submachine_exit(state, context).await
}

// uml[impl sm.trans.external-group-transition]
// sotu[impl history.record]
/// Exits the active leaf and then the composite states below `boundary`,
/// innermost first.
///
/// A final state has no exit behavior. The function removes the leaf after
/// its exit behavior returned, so the data of the leaf is alive during the
/// exit behavior. The removal drops the data of the leaf before the exit of
/// the composite states and before the effect of the transition. A machine
/// without a leaf has nothing to exit.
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
    let active = state.parent();

    record_step::<M>(history, state, boundary, target);

    // The data of the leaf drops before the composite states exit.
    drop(exit_leaf(machine, leaf, context).await?);

    exit_composites(machine, active, boundary, context).await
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

    let exited = exit_leaf(machine, leaf, context).await?;

    exit_composites(machine, active, None, context).await?;

    Ok(exited)
}

// uml[impl sm.entry.state-exit-behavior]
// uml[impl sm.entry.exit-behavior-last]
// uml[impl sm.entry.composite-exit-order]
// uml[impl sm.meta.final-state-no-exit-behavior]
// uml[impl sm.entry.left-after-exit-behavior]
// sotu[impl state.data+1]
/// Runs the exit behavior of the active leaf, after the history recorded it,
/// and then removes the leaf and returns it.
///
/// The exit of a submachine state is [`Behavior::submachine_exit`], which exits
/// the child first.
async fn exit_leaf<M: Behavior>(
    machine: &mut M,
    leaf: &mut Option<M::State>,
    context: &mut M::Context<'_, '_>,
) -> Result<Option<M::State>, M::Error> {
    let Some(state) = leaf.as_mut() else {
        return Ok(None);
    };

    match state.kind() {
        StateKind::Simple => machine.state_exit(state, context).await?,
        StateKind::Submachine => machine.submachine_exit(state, context).await?,
        StateKind::Final => {}
    }

    Ok(leaf.take())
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
