//! The functions that select and execute a transition on a machine.
//!
//! Each function is generic over the machine only and takes no closure. It is
//! a sequence of planner calls and behavior calls. The configuration is the
//! active leaf, which a function writes before it calls the entry behavior of
//! the leaf and removes after it called the exit behavior of the leaf.
//!
//! Selection finishes before execution starts. Selection calls only the
//! handlers of the states, and it changes no configuration.

use crate::blocking::Behavior;
use crate::planner::{Region, common_region, entry_path, exit_path, local_boundary, vertex_region};
use crate::target::Vertex;
use crate::{CompositeNode, Machine, Outcome, StateKind, StateNode, Target, Termination};

/// The result of a selection that did not fail.
pub(crate) enum Selection<M: Machine> {
    /// No state answered, so the event is discarded.
    Discarded,

    /// A state ran an internal transition.
    Consumed,

    /// A state deferred the event.
    Deferred(M::Event),

    /// A state selected a transition of the kind `kind`. The transition leaves
    /// the vertex of the state that answered.
    Transition {
        answerer: Answerer<M>,
        kind: Kind,
        target: Target<M>,
    },
}

/// The state that answered an event with a transition.
pub(crate) enum Answerer<M: Machine> {
    /// The active leaf answered. The region is the one that contains the leaf.
    Leaf(Region<M>),

    /// A composite state that contains the active leaf answered.
    Composite(M::CompositeState),
}

impl<M: Machine> Answerer<M> {
    /// Returns the region that the vertex of the answering state belongs to.
    ///
    /// This is the region of the next composite state that the event goes to.
    fn region(&self) -> Region<M> {
        match self {
            Self::Leaf(region) => *region,
            Self::Composite(composite) => composite.parent(),
        }
    }
}

/// The kind of a transition that a state selected.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) enum Kind {
    /// The state answered [`Outcome::Transition`].
    External,

    /// The state answered [`Outcome::LocalTransition`].
    Local,
}

/// The failure of a handler during selection, with the event that the engine
/// was selecting for.
pub(crate) struct SelectionFailure<M: Machine> {
    pub(crate) error: M::Error,
    pub(crate) event: M::Event,
}

// sotu[impl vp.selection]
// sotu[impl error.selection]
// uml[impl sm.evt.greedy-traversal]
// uml[impl sm.evt.selection-set]
// uml[impl sm.evt.selection-conditions]
// uml[impl sm.evt.one-enabled-transition-fires]
// uml[impl sm.evt.conflict-definition]
// uml[impl sm.evt.internal-transition-conflicts]
// uml[impl sm.evt.priority-partial-order]
// uml[impl sm.evt.priority-by-source-state]
// uml[impl sm.evt.priority-comparison]
// uml[impl sm.trans.transition-triggers]
// uml[impl sm.trans.transition-guard]
/// Offers `event` to the states of the configuration and returns what the
/// first answering state decided.
///
/// The offer starts at `leaf` and continues outward through the containing
/// composite states. The first answer other than [`Outcome::Unhandled`] ends
/// the selection, so a state has a higher priority than each state that
/// contains it. The function calls no behavior other than the handlers, and it
/// does not change the configuration.
///
/// A final state has no outgoing transition, so the function does not call
/// [`Behavior::state_event`] if `leaf` is a final state. The offer then starts
/// at the composite state that contains the final state.
///
/// If a handler returns an error, the selection calls no further handler and
/// returns the error together with the event. The leaf state is the same as
/// before the call.
///
/// The selection reports the kind of the transition and the state that
/// answered. It does not check whether a local transition is well-formed,
/// because that check is a part of the execution.
pub(crate) fn select<M: Behavior>(
    machine: &mut M,
    leaf: &mut M::State,
    event: M::Event,
    context: &mut M::Context<'_, '_>,
) -> Result<Selection<M>, SelectionFailure<M>> {
    // The state that answered last. The composite state of its region is the
    // next state that the event goes to.
    let mut answerer = Answerer::Leaf(leaf.parent());

    // uml[impl sm.meta.final-state-no-outgoing]
    let mut outcome = match leaf.kind() {
        StateKind::Final => Outcome::Unhandled,
        StateKind::Simple | StateKind::Submachine => {
            match machine.state_event(leaf, &event, context) {
                Ok(outcome) => outcome,
                Err(error) => return Err(SelectionFailure { error, event }),
            }
        }
    };

    loop {
        match outcome {
            Outcome::Unhandled => {}
            // uml[impl sm.trans.internal-kind]
            // uml[impl sm.meta.internal-self-loop]
            // sotu[impl am.entry-behavior]
            Outcome::Handled => return Ok(Selection::Consumed),
            Outcome::Defer => return Ok(Selection::Deferred(event)),
            Outcome::Transition(target) => {
                return Ok(Selection::Transition {
                    answerer,
                    kind: Kind::External,
                    target,
                });
            }
            Outcome::LocalTransition(target) => {
                return Ok(Selection::Transition {
                    answerer,
                    kind: Kind::Local,
                    target,
                });
            }
        }

        let Some(composite) = answerer.region() else {
            // uml[impl sm.evt.discard-unmatched-event]
            return Ok(Selection::Discarded);
        };

        answerer = Answerer::Composite(composite);
        outcome = match machine.composite_event(composite, &event, context) {
            Ok(outcome) => outcome,
            Err(error) => return Err(SelectionFailure { error, event }),
        };
    }
}

// uml[impl sm.trans.transition-directed-arc]
// uml[impl sm.trans.inside-compound-transition]
// uml[impl sm.trans.compound-transition-trace]
// uml[impl sm.trans.behavior-partial-order]
// uml[impl sm.trans.external-kind]
// uml[impl sm.trans.external-target-set]
// uml[impl sm.evt.execution-step-order]
/// Runs the transition of the kind `kind` to `target` from the state
/// `answerer`.
///
/// The transition exits the active leaf and the composite states below its
/// boundary, then runs its effect, and then enters `target`. The source is an
/// active state or a composite state that contains the active leaf, so the
/// boundary contains the active leaf. [`boundary`] gives the boundary.
///
/// An exit point belongs to no region of the machine, so its boundary is the
/// top region. The transition then exits every active state before it runs its
/// effect, and it returns [`Conclusion::Exited`].
///
/// A transition to the terminate pseudostate exits no state. It runs its effect
/// and returns [`Conclusion::Terminated`], and `leaf` stays as it was.
///
/// If a function returns an error, the engine calls no further function. The
/// leaf is then `None`, or it is the leaf that the engine wrote last. The
/// caller removes it.
pub(crate) fn execute<M: Behavior>(
    machine: &mut M,
    leaf: &mut Option<M::State>,
    answerer: Answerer<M>,
    kind: Kind,
    target: Target<M>,
    context: &mut M::Context<'_, '_>,
) -> Result<Conclusion<M>, M::Error> {
    let boundary = boundary::<M>(&answerer, kind, vertex_region::<M>(target.vertex()));

    // uml[impl sm.pseudo.terminate-ends-machine]
    if !matches!(target.vertex(), Vertex::Terminate) {
        exit_below(machine, leaf, boundary, context)?;
    }

    enter_segment(machine, leaf, boundary, target, context)
}

// uml[impl sm.trans.local-kind]
// uml[impl sm.trans.local-group-transition]
// uml[impl sm.meta.local-kind-literal]
// sotu[impl am.entry-behavior]
// sotu[impl illformed.local]
/// Returns the boundary of a transition from `answerer` to a vertex in the
/// region `target`.
///
/// The boundary of an external transition is the innermost region that
/// contains the region of `answerer` and `target`. The boundary of a local
/// transition is the answering composite state itself, so the transition
/// does not exit and enter this state. The composite states below it that
/// contain the active leaf are exited, and the entry runs from below it.
///
/// A local transition is well-formed if a composite state answered it and
/// properly contains the target vertex. A debug build asserts this. A release
/// build takes any other local transition as an external transition.
fn boundary<M: Machine>(answerer: &Answerer<M>, kind: Kind, target: Region<M>) -> Region<M> {
    if kind == Kind::Local {
        if let Answerer::Composite(source) = answerer
            && let Ok(boundary) = local_boundary::<M>(*source, target)
        {
            return boundary;
        }

        debug_assert!(
            false,
            "ill-formed local transition: the answering state must be a composite state that properly contains the target"
        );
    }

    common_region::<M>(answerer.region(), target)
}

// uml[impl sm.trans.external-group-transition]
// uml[impl sm.entry.state-exit-behavior]
// uml[impl sm.entry.exit-behavior-last]
// uml[impl sm.entry.composite-exit-order]
// uml[impl sm.meta.final-state-no-exit-behavior]
// uml[impl sm.entry.left-after-exit-behavior]
// sotu[impl state.data]
/// Exits the active leaf and then the composite states below `boundary`,
/// innermost first.
///
/// A final state has no exit behavior. The function removes the leaf after
/// its exit behavior returned, so the data of the leaf is alive during the
/// exit behavior. The removal drops the data of the leaf before the exit of
/// the composite states and before the effect of the transition. A machine
/// without a leaf has nothing to exit.
fn exit_below<M: Behavior>(
    machine: &mut M,
    leaf: &mut Option<M::State>,
    boundary: Region<M>,
    context: &mut M::Context<'_, '_>,
) -> Result<(), M::Error> {
    let Some(state) = leaf.as_mut() else {
        return Ok(());
    };
    let active = state.parent();

    if state.kind() != StateKind::Final {
        machine.state_exit(state, context)?;
    }

    *leaf = None;

    for composite in exit_path::<M>(active, boundary) {
        machine.composite_exit(composite, context)?;
    }

    Ok(())
}

/// The failure of a function after the engine made a state the active leaf.
///
/// The two origins have different consequences. A failing completion function
/// leaves the machine in the leaf that it entered, and a failing function of
/// the transition that a completion function selected leaves the machine
/// without a configuration.
pub(crate) enum Interruption<E> {
    /// A completion function returned the error.
    Completion(E),

    /// The execution of a transition returned the error.
    Execution(E),
}

/// How a transition or a chain of completion transitions ended.
pub(crate) enum Conclusion<M: Machine> {
    /// The machine is in an active leaf and waits for the next event, or it has
    /// no configuration because a transition ended at a vertex that the driver
    /// cannot enter.
    Settled,

    /// The top region of the machine reached a final state.
    Completed,

    /// A transition left the machine through an exit point. The machine
    /// exited every state before it ran the effect of the transition. A parent
    /// of a submachine reads the exit point from this value.
    Exited(M::ExitPoint),

    /// A transition went to the terminate pseudostate. The machine ran no exit
    /// behavior. The leaf is the leaf that was active before the transition.
    Terminated,
}

impl<M: Machine> Conclusion<M> {
    /// Returns the termination that this conclusion causes for a root machine,
    /// or `None` if the machine stays active.
    pub(crate) fn into_termination(self) -> Option<Termination<M>> {
        match self {
            Self::Settled => None,
            Self::Completed => Some(Termination::Completed),
            Self::Exited(exit_point) => Some(Termination::Exited(exit_point)),
            Self::Terminated => Some(Termination::Terminated),
        }
    }
}

/// Raises the completion events that a transition causes, unless the
/// transition ended the machine.
///
/// `conclusion` is the result of the transition. If it is
/// [`Conclusion::Settled`], the function runs [`complete`]. Any other
/// conclusion returns as it is, because a machine that left through an exit
/// point has no leaf that could complete.
pub(crate) fn settle<M: Behavior>(
    machine: &mut M,
    leaf: &mut Option<M::State>,
    conclusion: Conclusion<M>,
    context: &mut M::Context<'_, '_>,
) -> Result<Conclusion<M>, Interruption<M::Error>> {
    match conclusion {
        Conclusion::Settled => complete(machine, leaf, context),
        Conclusion::Completed | Conclusion::Exited(_) | Conclusion::Terminated => Ok(conclusion),
    }
}

// uml[impl sm.trans.completion-transition]
// uml[impl sm.trans.completion-simple-state]
// uml[impl sm.trans.completion-composite-state]
// uml[impl sm.trans.completion-dispatch-priority]
// uml[impl sm.trans.completion-transition-guard]
// uml[impl sm.trans.compound-transition-roots]
// uml[impl sm.evt.completion-event-priority]
// uml[impl sm.hier.stable-configuration]
// uml[impl sm.hier.final-state]
// uml[impl sm.hier.composite-state-exit]
// uml[impl sm.meta.final-state-no-outgoing]
/// Raises the completion event of the active leaf, and of each leaf that a
/// completion transition enters, until the configuration is stable.
///
/// A completion event has priority over every other event, so the function
/// runs before the engine returns from the step that made the leaf active.
///
/// - A simple state has a completion event right after its entry behavior. The
///   function asks [`Behavior::state_completion`]. A returned transition has
///   the state as its source.
/// - A final state in the region of a composite state completes this region.
///   The function asks [`Behavior::composite_completion`]. A returned
///   transition has the composite state as its source, so it exits the final
///   state and the composite state. A final state has no completion
///   transition of its own.
/// - A final state in the top region completes the machine. The function
///   returns [`Conclusion::Completed`] and calls no function. The leaf stays
///   as it is, and the caller removes it.
/// - The configuration is stable in every other case, and after the answer
///   [`Outcome::Unhandled`]. The completion event is consumed in both cases,
///   so it is not raised again while the leaf stays active.
///
/// Each completion transition runs as a step of a loop, so the stack does not
/// grow with the length of a chain of completion transitions.
///
/// If a completion function returns an error, the function returns it as
/// [`Interruption::Completion`]. The leaf is the state that the engine entered
/// last. If a function of a completion transition returns an error, the
/// function returns it as [`Interruption::Execution`], and the caller removes
/// the leaf.
pub(crate) fn complete<M: Behavior>(
    machine: &mut M,
    leaf: &mut Option<M::State>,
    context: &mut M::Context<'_, '_>,
) -> Result<Conclusion<M>, Interruption<M::Error>> {
    loop {
        // A machine without a leaf has no state that can complete.
        let Some(state) = leaf.as_mut() else {
            return Ok(Conclusion::Settled);
        };

        let (answerer, outcome) = match state.kind() {
            StateKind::Simple => {
                let region = state.parent();
                let outcome = machine
                    .state_completion(state, context)
                    .map_err(Interruption::Completion)?;

                (Answerer::Leaf(region), outcome)
            }
            StateKind::Final => {
                // A final state in the top region completes the machine
                // itself, which is no completion event of a state.
                let Some(composite) = state.parent() else {
                    // uml[impl sm.trans.termination-on-completion]
                    // uml[impl sm.core.stable-vertices]
                    return Ok(Conclusion::Completed);
                };
                let outcome = machine
                    .composite_completion(composite, context)
                    .map_err(Interruption::Completion)?;

                (Answerer::Composite(composite), outcome)
            }
            StateKind::Submachine => return Ok(Conclusion::Settled),
        };

        let Some(target) = completion_target(outcome) else {
            return Ok(Conclusion::Settled);
        };

        let conclusion = execute(machine, leaf, answerer, Kind::External, target, context)
            .map_err(Interruption::Execution)?;

        // A transition that leaves the machine ends the chain, because the
        // machine has no leaf that could complete.
        if !matches!(conclusion, Conclusion::Settled) {
            return Ok(conclusion);
        }
    }
}

// sotu[impl illformed.outcome]
/// Returns the target of the transition that a completion function selected,
/// or `None` if it selected none.
///
/// A completion event has no trigger, so a completion function can select a
/// transition or none. The answers [`Outcome::Handled`], [`Outcome::Defer`]
/// and [`Outcome::LocalTransition`] are logic errors. A debug build asserts
/// this. A release build takes each of them as [`Outcome::Unhandled`].
fn completion_target<M: Machine>(outcome: Outcome<M>) -> Option<Target<M>> {
    match outcome {
        Outcome::Transition(target) => Some(target),
        Outcome::Unhandled => None,
        Outcome::Handled | Outcome::Defer | Outcome::LocalTransition(_) => {
            debug_assert!(
                false,
                "ill-formed completion outcome: a completion function answers a transition or `Unhandled`"
            );

            None
        }
    }
}

// uml[impl sm.trans.initial-transition-root]
/// Runs the initial compound transition of the machine.
///
/// The transition starts in the top region and leaves the active leaf in
/// `leaf`. If it ends at a vertex that the driver cannot enter, or at an exit
/// point, `leaf` is `None`.
pub(crate) fn initialize<M: Behavior>(
    machine: &mut M,
    leaf: &mut Option<M::State>,
    context: &mut M::Context<'_, '_>,
) -> Result<Conclusion<M>, M::Error> {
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
///
/// An exit point leaves the machine. The segment first exits the composite
/// states that it entered itself, innermost first. These are the composite
/// states that contain the initial transition of a composite state that has an
/// exit point as its target. The states that were active before the transition
/// are already exited. The segment then runs the effect and returns
/// [`Conclusion::Exited`].
pub(crate) fn enter_segment<M: Behavior>(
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
                machine.composite_exit(composite, context)?;
            }
        }

        let (vertex, effect) = target.into_parts();

        // uml[impl sm.entry.entry-after-effect]
        // uml[impl sm.trans.effect-before-composite-entry]
        // uml[impl sm.evt.effect-at-common-ancestor]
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
            Vertex::Exit(exit_point) => return Ok(Conclusion::Exited(exit_point)),
            // sotu[impl root.terminate]
            Vertex::Terminate => return Ok(Conclusion::Terminated),
            Vertex::Choice(_) | Vertex::Submachine(_) => {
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
fn enter_state<M: Behavior>(
    machine: &mut M,
    leaf: &mut Option<M::State>,
    boundary: Region<M>,
    state: M::State,
    context: &mut M::Context<'_, '_>,
) -> Result<Conclusion<M>, M::Error> {
    match state.kind() {
        StateKind::Simple => {
            enter_path(machine, boundary, state.parent(), context)?;

            let state = leaf.insert(state);

            machine.state_entry(state, context)?;

            Ok(Conclusion::Settled)
        }
        StateKind::Final => {
            enter_path(machine, boundary, state.parent(), context)?;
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
