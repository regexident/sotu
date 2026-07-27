//! The functions that select and execute a transition on a machine.
//!
//! Each function is generic over the machine only and takes no closure. It is
//! a sequence of planner calls and behavior calls, and it awaits each behavior
//! call. The functions have the names, the order and the statements of the
//! functions in the blocking driver. Each change of one driver changes the
//! other in the same way. A behavior call is the only place where a function
//! can suspend.
//!
//! The configuration is the active leaf, which a function writes before it
//! calls the entry behavior of the leaf and removes after it called the exit
//! behavior of the leaf.
//!
//! Selection finishes before execution starts. Selection calls only the
//! handlers of the states, and it changes no configuration.

use crate::awaitable::Behavior;
use crate::planner::{Conclusion, Region, entry_path, exit_path};
use crate::target::Vertex;
use crate::{CompositeNode, Machine, StateKind, StateNode, Target};

// uml[impl sm.trans.initial-transition-root]
/// Runs the initial compound transition of the machine.
///
/// The transition starts in the top region and leaves the active leaf in
/// `leaf`. If it ends at a vertex that the driver cannot enter, or at an exit
/// point, `leaf` is `None`.
pub(crate) async fn initialize<M: Behavior>(
    machine: &mut M,
    leaf: &mut Option<M::State>,
    context: &mut M::Context<'_, '_>,
) -> Result<Conclusion<M>, M::Error> {
    enter_segment(machine, leaf, None, M::initial(), context).await
}

// uml[impl sm.core.region-activation-time]
/// Runs a segment of a transition that enters `target` from inside `boundary`.
///
/// The segment runs the effect of `target`, enters the composite states
/// between `boundary` and the target vertex, and resolves the vertex. A
/// composite state starts its own initial transition as the next segment, from
/// inside that composite state. A loop runs these segments one after the
/// other, so the stack does not grow with the depth of the hierarchy.
///
/// An exit point leaves the machine. The segment first exits the composite
/// states that it entered itself, innermost first. These are the composite
/// states that contain the initial transition of a composite state that has an
/// exit point as its target. The states that were active before the transition
/// are already exited. The segment then runs the effect and returns
/// [`Conclusion::Exited`].
pub(crate) async fn enter_segment<M: Behavior>(
    machine: &mut M,
    leaf: &mut Option<M::State>,
    mut boundary: Region<M>,
    mut target: Target<M>,
    context: &mut M::Context<'_, '_>,
) -> Result<Conclusion<M>, M::Error> {
    loop {
        // sotu[impl root.exit-point]
        // uml[impl sm.core.transitive-vertices]
        if matches!(target.vertex(), Vertex::Exit(_)) {
            for composite in exit_path::<M>(boundary, None) {
                machine.composite_exit(composite, context).await?;
            }
        }

        let (vertex, effect) = target.into_parts();

        // uml[impl sm.entry.entry-after-effect]
        // uml[impl sm.trans.effect-before-composite-entry]
        // uml[impl sm.evt.effect-at-common-ancestor]
        if let Some(effect) = effect {
            machine.effect(effect, context).await?;
        }

        let composite = match vertex {
            Vertex::State(state) => {
                return enter_state(machine, leaf, boundary, state, context).await;
            }
            Vertex::Composite(composite) => composite,
            Vertex::History(composite) => {
                debug_assert!(
                    false,
                    "the driver cannot enter a history target, it enters the composite state by default"
                );

                composite
            }
            Vertex::Exit(exit_point) => return Ok(Conclusion::Exited(exit_point)),
            // sotu[impl root.terminate]
            Vertex::Terminate => return Ok(Conclusion::Terminated),
            Vertex::Choice(_) | Vertex::Submachine(_) => {
                return leave_unconfigured::<M>(leaf);
            }
        };

        enter_path(machine, boundary, composite.parent(), context).await?;
        machine.composite_entry(composite, context).await?;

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
async fn enter_path<M: Behavior>(
    machine: &mut M,
    boundary: Region<M>,
    target: Region<M>,
    context: &mut M::Context<'_, '_>,
) -> Result<(), M::Error> {
    for composite in entry_path::<M>(boundary, target) {
        machine.composite_entry(composite, context).await?;
    }

    Ok(())
}

// uml[impl sm.entry.state-entry-behavior]
// uml[impl sm.meta.final-state-no-entry-behavior]
// uml[impl sm.entry.membership-before-behaviors]
// sotu[impl state.data]
/// Makes `state` the active leaf after the entry of the composite states
/// between `boundary` and `state`.
///
/// The leaf holds the data that `state` carries from the moment it is active,
/// so the entry behavior and each later function of the state receive it.
///
/// A final state has no behavior, so its entry runs no function.
async fn enter_state<M: Behavior>(
    machine: &mut M,
    leaf: &mut Option<M::State>,
    boundary: Region<M>,
    state: M::State,
    context: &mut M::Context<'_, '_>,
) -> Result<Conclusion<M>, M::Error> {
    match state.kind() {
        StateKind::Simple => {
            enter_path(machine, boundary, state.parent(), context).await?;

            let state = leaf.insert(state);

            machine.state_entry(state, context).await?;

            Ok(Conclusion::Settled)
        }
        StateKind::Final => {
            enter_path(machine, boundary, state.parent(), context).await?;
            *leaf = Some(state);

            Ok(Conclusion::Settled)
        }
        StateKind::Submachine => leave_unconfigured::<M>(leaf),
    }
}

/// Ends a transition at a vertex that the driver cannot enter.
///
/// A debug build asserts that this does not happen. A release build removes
/// the active leaf, so that the machine has no configuration.
fn leave_unconfigured<M: Machine>(leaf: &mut Option<M::State>) -> Result<Conclusion<M>, M::Error> {
    debug_assert!(false, "the driver cannot enter this kind of vertex");

    *leaf = None;

    Ok(Conclusion::Settled)
}
