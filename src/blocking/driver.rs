//! The functions that execute a transition on a machine.
//!
//! Each function is generic over the machine only and takes no closure. It is
//! a sequence of planner calls and behavior calls. The configuration is the
//! active leaf, which a function writes before it calls the entry behavior of
//! the leaf.

use crate::blocking::Behavior;
use crate::planner::{Region, entry_path};
use crate::target::Vertex;
use crate::{CompositeNode, Machine, StateKind, StateNode, Target};

// uml[impl sm.trans.initial-transition-root]
/// Runs the initial compound transition of the machine.
///
/// The transition starts in the top region and leaves the active leaf in
/// `leaf`. If it ends at a vertex that the driver cannot enter, `leaf` is
/// `None`.
pub(crate) fn initialize<M: Behavior>(
    machine: &mut M,
    leaf: &mut Option<M::State>,
    context: &mut M::Context<'_, '_>,
) -> Result<(), M::Error> {
    enter_segment(machine, leaf, None, M::initial(), context)
}

// uml[impl sm.core.region-activation-time]
/// Runs a segment of a transition that enters `target` from inside `boundary`.
///
/// The segment runs the effect of `target`, enters the composite states
/// between `boundary` and the target vertex, and resolves the vertex. A
/// composite state starts its own initial transition as the next segment, from
/// inside that composite state. A loop runs these segments one after the
/// other, so the stack does not grow with the depth of the hierarchy.
pub(crate) fn enter_segment<M: Behavior>(
    machine: &mut M,
    leaf: &mut Option<M::State>,
    mut boundary: Region<M>,
    mut target: Target<M>,
    context: &mut M::Context<'_, '_>,
) -> Result<(), M::Error> {
    loop {
        let (vertex, effect) = target.into_parts();

        // uml[impl sm.entry.entry-after-effect]
        // uml[impl sm.trans.effect-before-composite-entry]
        if let Some(effect) = effect {
            machine.effect(effect, context)?;
        }

        let composite = match vertex {
            Vertex::State(state) => {
                return enter_state(machine, leaf, boundary, state, context);
            }
            Vertex::Composite(composite) => composite,
            Vertex::History(composite) => {
                debug_assert!(
                    false,
                    "the driver cannot enter a history target, it enters the composite state by default"
                );

                composite
            }
            Vertex::Choice(_) | Vertex::Submachine(_) | Vertex::Exit(_) | Vertex::Terminate => {
                return leave_unconfigured::<M>(leaf);
            }
        };

        enter_path(machine, boundary, composite.parent(), context)?;
        machine.composite_entry(composite, context)?;

        // uml[impl sm.entry.composite-default-entry]
        // uml[impl sm.core.region-default-activation]
        // uml[impl sm.pseudo.initial-pseudostate-start]
        boundary = Some(composite);
        target = composite.initial();
    }
}

// uml[impl sm.core.region-explicit-activation]
// uml[impl sm.entry.composite-explicit-entry]
/// Enters the composite states between `boundary` and the region `target`,
/// outermost first.
fn enter_path<M: Behavior>(
    machine: &mut M,
    boundary: Region<M>,
    target: Region<M>,
    context: &mut M::Context<'_, '_>,
) -> Result<(), M::Error> {
    for composite in entry_path::<M>(boundary, target) {
        machine.composite_entry(composite, context)?;
    }

    Ok(())
}

/// Makes `state` the active leaf after the entry of the composite states
/// between `boundary` and `state`.
///
/// A final state has no behavior, so its entry runs no function.
fn enter_state<M: Behavior>(
    machine: &mut M,
    leaf: &mut Option<M::State>,
    boundary: Region<M>,
    state: M::State,
    context: &mut M::Context<'_, '_>,
) -> Result<(), M::Error> {
    match state.kind() {
        StateKind::Simple => {
            enter_path(machine, boundary, state.parent(), context)?;

            let state = leaf.insert(state);

            machine.state_entry(state, context)
        }
        StateKind::Final => {
            enter_path(machine, boundary, state.parent(), context)?;
            *leaf = Some(state);

            Ok(())
        }
        StateKind::Submachine => leave_unconfigured::<M>(leaf),
    }
}

/// Ends a transition at a vertex that the driver cannot enter.
///
/// A debug build asserts that this does not happen. A release build removes
/// the active leaf, so that the machine has no configuration.
fn leave_unconfigured<M: Machine>(leaf: &mut Option<M::State>) -> Result<(), M::Error> {
    debug_assert!(false, "the driver cannot enter this kind of vertex");

    *leaf = None;

    Ok(())
}
