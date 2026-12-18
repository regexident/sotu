//! The functions that exit the active states of a machine.
//!
//! A transition and the exit of a submachine state use these functions. Each
//! function removes the leaf after the exit behavior of the leaf returned.

use crate::awaitable::Behavior;
use crate::planner::{Region, exit_path, record_exit, record_step};
use crate::target::Vertex;
use crate::{StateKind, StateNode};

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

    record_step::<M>(history, state, boundary, target);

    exit_leaf(machine, leaf, history, boundary, context).await
}

/// Exits every active state of the machine, innermost first.
///
/// A parent calls the function for the child of a submachine state that it
/// leaves. The function records the leaf in the history of each composite
/// state with history that contains it, as [`record_exit`] says, and then exits
/// the leaf and each composite state that contains it, as [`exit_below`] does
/// for a boundary that is the top region. A machine without a leaf has nothing
/// to exit.
pub(crate) async fn exit_all<M: Behavior>(
    machine: &mut M,
    leaf: &mut Option<M::State>,
    history: &mut M::History,
    context: &mut M::Context<'_, '_>,
) -> Result<(), M::Error> {
    let Some(state) = leaf.as_ref() else {
        return Ok(());
    };

    record_exit::<M>(history, state);

    exit_leaf(machine, leaf, history, None, context).await
}

// uml[impl sm.entry.state-exit-behavior]
// uml[impl sm.entry.exit-behavior-last]
// uml[impl sm.entry.composite-exit-order]
// uml[impl sm.meta.final-state-no-exit-behavior]
// uml[impl sm.entry.left-after-exit-behavior]
// sotu[impl state.data]
/// Exits the active leaf and then the composite states below `boundary`,
/// innermost first, after the history recorded the leaf.
///
/// The exit of a submachine state is [`Behavior::submachine_exit`], which exits
/// the child first.
async fn exit_leaf<M: Behavior>(
    machine: &mut M,
    leaf: &mut Option<M::State>,
    history: &mut M::History,
    boundary: Region<M>,
    context: &mut M::Context<'_, '_>,
) -> Result<(), M::Error> {
    let Some(state) = leaf.as_mut() else {
        return Ok(());
    };
    let active = state.parent();

    match state.kind() {
        StateKind::Simple => machine.state_exit(state, context).await?,
        StateKind::Submachine => machine.submachine_exit(leaf, history, context).await?,
        StateKind::Final => {}
    }

    *leaf = None;

    for composite in exit_path::<M>(active, boundary) {
        machine.composite_exit(composite, context).await?;
    }

    Ok(())
}
