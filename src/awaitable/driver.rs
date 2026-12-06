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

use core::ops::ControlFlow;

use crate::awaitable::Behavior;
use crate::planner::{
    Answerer, Conclusion, Interruption, Kind, Recovery, Region, Selection, SelectionFailure,
    StepFailure, Stepped, boundary, choice_boundary, completion_target, entry_path, exit_path,
    failed, finish_recovery, record_exit, record_step, restore, vertex_region,
};
use crate::submachine::{DispatchFailure, Dispatched, EnterFailure, Entered, Entrance};
use crate::target::Vertex;
use crate::{CompositeNode, Outcome, StateKind, StateNode, Target};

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
// uml[impl sm.trans.guard-evaluation-time]
/// Offers `event` to the states of the configuration and returns what the
/// first answering state decided.
///
/// The offer starts at `leaf` and continues outward through the containing
/// composite states. The first answer other than [`Outcome::Unhandled`] ends
/// the selection, so a state has a higher priority than each state that
/// contains it. The function calls no behavior other than the handlers, and it
/// does not change the configuration. If no state answers, the function gives
/// the event back in [`Selection::Discarded`].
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
pub(crate) async fn select<M: Behavior>(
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
            match machine.state_event(leaf, &event, context).await {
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
            // The event returns by value, so that the caller can store it
            // without a copy. A state that defers ends the selection, so it
            // hides the answer of each state that contains it.
            // sotu[impl vp.deferred-storage]
            // uml[impl sm.evt.discard-unmatched-event]
            // uml[impl sm.evt.deferred-triggers]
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
            return Ok(Selection::Discarded(event));
        };

        answerer = Answerer::Composite(composite);
        outcome = match machine.composite_event(composite, &event, context).await {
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
/// The transition records the leaf that was active when it began in the history
/// of the composite states that [`record_step`] names, before any exit
/// behavior runs. A transition to the terminate pseudostate exits no state, so
/// it records nothing.
///
/// If a function returns an error, the engine calls no further function. The
/// leaf is then `None`, or it is the leaf that the engine wrote last, or it is
/// the leaf whose exit behavior failed. The caller removes it. The function
/// returns the error as [`Interruption::Execution`].
pub(crate) async fn execute<M: Behavior>(
    machine: &mut M,
    leaf: &mut Option<M::State>,
    history: &mut M::History,
    answerer: Answerer<M>,
    kind: Kind,
    target: Target<M>,
    context: &mut M::Context<'_, '_>,
) -> Result<Conclusion<M>, Interruption<M::Error>> {
    let boundary = boundary::<M>(&answerer, kind, vertex_region::<M>(target.vertex()));

    // uml[impl sm.pseudo.terminate-ends-machine]
    if !matches!(target.vertex(), Vertex::Terminate) {
        exit_below(machine, leaf, history, boundary, target.vertex(), context).await?;
    }

    enter_segment(machine, leaf, history, boundary, target, context).await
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
async fn exit_below<M: Behavior>(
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

/// Raises the completion events that a transition causes, unless the
/// transition ended the machine.
///
/// `conclusion` is the result of the transition. If it is
/// [`Conclusion::Settled`], the function runs [`complete`]. Any other
/// conclusion returns as it is, because a machine that left through an exit
/// point has no leaf that could complete.
pub(crate) async fn settle<M: Behavior>(
    machine: &mut M,
    leaf: &mut Option<M::State>,
    history: &mut M::History,
    conclusion: Conclusion<M>,
    context: &mut M::Context<'_, '_>,
) -> Result<Conclusion<M>, Interruption<M::Error>> {
    match conclusion {
        Conclusion::Settled => complete(machine, leaf, history, context).await,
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
/// - A submachine state has a completion event when its child is in a final
///   state of its top region, which [`Behavior::submachine_completed`] tells.
///   The function then asks [`Behavior::state_completion`], as for a simple
///   state. The child raised its own completion events before, when it entered
///   the final state.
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
pub(crate) async fn complete<M: Behavior>(
    machine: &mut M,
    leaf: &mut Option<M::State>,
    history: &mut M::History,
    context: &mut M::Context<'_, '_>,
) -> Result<Conclusion<M>, Interruption<M::Error>> {
    loop {
        // A machine without a leaf has no state that can complete.
        let Some(state) = leaf.as_mut() else {
            return Ok(Conclusion::Settled);
        };

        let kind = state.kind();

        // uml[impl sm.trans.completion-submachine-state]
        // A submachine state completes only when its child is in a final state
        // of its top region. The child raised its own completion events before.
        if kind == StateKind::Submachine && !machine.submachine_completed(state) {
            return Ok(Conclusion::Settled);
        }

        let (answerer, outcome) = match kind {
            StateKind::Simple | StateKind::Submachine => {
                let region = state.parent();
                let outcome = machine
                    .state_completion(state, context)
                    .await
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
                    .await
                    .map_err(Interruption::Completion)?;

                (Answerer::Composite(composite), outcome)
            }
        };

        let Some(target) = completion_target(outcome) else {
            return Ok(Conclusion::Settled);
        };

        let conclusion = execute(
            machine,
            leaf,
            history,
            answerer,
            Kind::External,
            target,
            context,
        )
        .await?;

        // A transition that leaves the machine ends the chain, because the
        // machine has no leaf that could complete.
        if !matches!(conclusion, Conclusion::Settled) {
            return Ok(conclusion);
        }
    }
}

// sotu[impl error.recovery]
/// Deals with the failure `error` of a behavior during a transition.
///
/// The function asks [`Behavior::recovery`] for a target. Without one, the
/// machine has no configuration and is poisoned. With one, the function drops
/// what is left of the configuration, which drops its data and runs no exit
/// behavior, and then enters the target from the top region. Entry behaviors
/// and the effect of the target run as in an initial transition, and the
/// completion events follow.
///
/// The machine stays without a configuration while the target is entered. A
/// failure of a behavior in this transition therefore leaves the machine
/// poisoned, and the failure that it reports is the error of that behavior.
/// A failing completion function leaves the machine active in the leaf that
/// the engine entered, and the function returns its error as `Err`.
///
/// A recovery target that ends the machine returns [`Recovery::Ended`]. The
/// leaf stays as the conclusion left it, and the caller removes it if the
/// conclusion ends a root machine.
pub(crate) async fn recover<M: Behavior>(
    machine: &mut M,
    leaf: &mut Option<M::State>,
    history: &mut M::History,
    error: M::Error,
    context: &mut M::Context<'_, '_>,
) -> Result<Recovery<M>, M::Error> {
    let target = machine.recovery(&error, context).await;

    // sotu[impl error.execution]
    // A failed step leaves no configuration, also if the failing function was
    // the entry behavior of the new leaf. This drops the data of the leaf.
    *leaf = None;

    let Some(target) = target else {
        return Ok(Recovery::Poisoned(error));
    };

    let result = match enter_segment(machine, leaf, history, None, target, context).await {
        Ok(conclusion) => settle(machine, leaf, history, conclusion, context).await,
        Err(interruption) => Err(interruption),
    };

    finish_recovery(leaf, error, result)
}

/// Handles `event` and returns when the machine is in a stable configuration
/// again.
///
/// If the active leaf is a submachine state, the child of the state handles the
/// event first, as [`offer`] says. The step then selects a transition, runs it,
/// and raises the completion events that it causes, as [`select`], [`execute`]
/// and [`settle`] define. If the transition fails, the step applies
/// [`recover`]. The machine has a leaf when the caller calls the function.
///
/// The step does not end a machine. The caller reads the conclusion of a
/// transition and ends a root machine.
pub(crate) async fn step<M: Behavior>(
    machine: &mut M,
    leaf: &mut Option<M::State>,
    history: &mut M::History,
    event: M::Event,
    context: &mut M::Context<'_, '_>,
) -> Result<Stepped<M>, StepFailure<M>> {
    // The check is here and not in `offer`, so that a machine without a
    // submachine state does not contain the call.
    let event = if leaf
        .as_ref()
        .is_some_and(|state| state.kind() == StateKind::Submachine)
    {
        match offer(machine, leaf, history, event, context).await {
            ControlFlow::Continue(event) => event,
            ControlFlow::Break(result) => return result,
        }
    } else {
        event
    };

    let Some(state) = leaf.as_mut() else {
        debug_assert!(false, "a step needs a machine that has a leaf");

        return Ok(Stepped::Discarded(event));
    };

    match select(machine, state, event, context).await {
        Ok(Selection::Discarded(event)) => Ok(Stepped::Discarded(event)),
        Ok(Selection::Consumed) => Ok(Stepped::Consumed),
        Ok(Selection::Deferred(event)) => Ok(Stepped::Deferred(event)),
        Ok(Selection::Transition {
            answerer,
            kind,
            target,
        }) => {
            let result =
                match execute(machine, leaf, history, answerer, kind, target, context).await {
                    Ok(conclusion) => settle(machine, leaf, history, conclusion, context).await,
                    Err(interruption) => Err(interruption),
                };

            conclude(machine, leaf, history, result, context).await
        }
        Err(failure) => Err(StepFailure::Selection(failure)),
    }
}

// sotu[impl error.submachine]
/// Offers `event` to the child of the active submachine state. The caller calls
/// the function only if the active leaf is a submachine state.
///
/// The child selects before the submachine state and the composite states that
/// contain it, because a state of the child is nearer to the active leaf. The
/// function returns [`ControlFlow::Continue`] with the event if the child leaves
/// it unhandled, and the step goes on with the handler of the submachine state.
/// In each other case the function returns the result of the step.
///
/// The child runs its own transition and the completion events that it causes.
/// If the child reached a final state of its top region, the function raises
/// the completion event of the submachine state. A failure that the child
/// reports is a failure of a handler of this machine, of a completion function
/// of this machine, or of a transition of this machine. The last one makes this
/// machine recover. If the child recovered, it is active in its recovery target,
/// and the submachine state stays active.
async fn offer<M: Behavior>(
    machine: &mut M,
    leaf: &mut Option<M::State>,
    history: &mut M::History,
    event: M::Event,
    context: &mut M::Context<'_, '_>,
) -> ControlFlow<Result<Stepped<M>, StepFailure<M>>, M::Event> {
    if leaf.is_none() {
        return ControlFlow::Continue(event);
    }

    match machine
        .submachine_dispatch(leaf, history, event, context)
        .await
    {
        Ok(Dispatched::Unhandled(event)) => ControlFlow::Continue(event),
        Ok(Dispatched::Consumed) => ControlFlow::Break(Ok(Stepped::Consumed)),
        Ok(Dispatched::Deferred(event)) => ControlFlow::Break(Ok(Stepped::Deferred(event))),
        Ok(Dispatched::Transitioned) => {
            ControlFlow::Break(Ok(Stepped::Concluded(Conclusion::Settled)))
        }
        Ok(Dispatched::Completed) => {
            let result = settle(machine, leaf, history, Conclusion::Settled, context).await;

            ControlFlow::Break(conclude(machine, leaf, history, result, context).await)
        }
        Ok(Dispatched::Terminated) => {
            ControlFlow::Break(Ok(Stepped::Concluded(Conclusion::Terminated)))
        }
        Err(DispatchFailure::Selection { error, event }) => {
            ControlFlow::Break(Err(StepFailure::Selection(SelectionFailure {
                error,
                event,
            })))
        }
        Err(DispatchFailure::Completion(error)) => {
            ControlFlow::Break(Err(StepFailure::Completion(error)))
        }
        Err(DispatchFailure::Execution(error)) => {
            let recovery = recover(machine, leaf, history, error, context).await;

            ControlFlow::Break(Err(failed(recovery)))
        }
        Err(DispatchFailure::Recovered(error)) => {
            // The recovery target of the child can be a final state of its top
            // region, which completes the submachine state.
            let result = settle(machine, leaf, history, Conclusion::Settled, context).await;

            ControlFlow::Break(Err(failed(finish_recovery(leaf, error, result))))
        }
        Err(DispatchFailure::Terminated(error)) => ControlFlow::Break(Err(StepFailure::Execution(
            Recovery::Ended(error, Conclusion::Terminated),
        ))),
    }
}

/// Returns the result of a step whose transition ran as `result`.
///
/// A failing behavior of the transition makes the machine recover.
async fn conclude<M: Behavior>(
    machine: &mut M,
    leaf: &mut Option<M::State>,
    history: &mut M::History,
    result: Result<Conclusion<M>, Interruption<M::Error>>,
    context: &mut M::Context<'_, '_>,
) -> Result<Stepped<M>, StepFailure<M>> {
    match result {
        Ok(conclusion) => Ok(Stepped::Concluded(conclusion)),
        // sotu[impl error.completion]
        // The completion event is consumed and the leaf is the state that the
        // engine entered last.
        Err(Interruption::Completion(error)) => Err(StepFailure::Completion(error)),
        Err(Interruption::Execution(error)) => Err(failed(
            recover(machine, leaf, history, error, context).await,
        )),
    }
}

// uml[impl sm.trans.initial-transition-root]
/// Runs the initial compound transition of the machine, or the transition of
/// `entry_point`.
///
/// The transition starts in the top region and leaves the active leaf in
/// `leaf`. If it ends at an exit point or at the terminate pseudostate, `leaf` is
/// `None`.
///
/// A parent that enters the machine as a submachine gives `entry_point`. The
/// transition is then the one that [`crate::Machine::entry_point`] returns, and the
/// initial transition of the machine does not run. A root machine gives `None`.
pub(crate) async fn initialize<M: Behavior>(
    machine: &mut M,
    leaf: &mut Option<M::State>,
    history: &mut M::History,
    entry_point: Option<M::EntryPoint>,
    context: &mut M::Context<'_, '_>,
) -> Result<Conclusion<M>, Interruption<M::Error>> {
    let target = match entry_point {
        Some(entry_point) => M::entry_point(entry_point),
        None => M::initial(),
    };

    enter_segment(machine, leaf, history, None, target, context).await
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
/// A choice is resolved when the traversal reaches it. The segment enters the
/// composite states down to the region of the choice and calls the choice
/// function. The function sees the changes that the effect of the segment made.
/// The target that it returns is the next segment, with the choice as its
/// source. [`choice_boundary`] gives the boundary of this segment. The segment
/// exits the composite states between the region of the choice and this
/// boundary, and then runs like each other segment. A chain of choices runs in
/// the same loop.
///
/// A history target is resolved when the traversal reaches it. The segment
/// enters the composite states down to the composite state of the history, and
/// [`restore`] gives the target of the next segment, which starts inside that
/// composite state. The next segment enters the recorded configuration or the
/// default entry like each other segment.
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
    history: &mut M::History,
    mut boundary: Region<M>,
    mut target: Target<M>,
    context: &mut M::Context<'_, '_>,
) -> Result<Conclusion<M>, Interruption<M::Error>> {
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
                return enter_state(machine, leaf, history, boundary, state, context).await;
            }
            Vertex::Composite(composite) => composite,
            // A history target enters its composite state and then runs the
            // segment that `restore` gives from inside it. A transition from
            // inside the composite state has the composite state as its
            // boundary, so the composite state stays active and runs neither
            // its exit nor its entry behavior.
            Vertex::History(composite) => {
                enter_path(machine, boundary, Some(composite), context).await?;

                target = restore::<M>(composite, history);
                boundary = Some(composite);

                continue;
            }
            Vertex::Exit(exit_point) => return Ok(Conclusion::Exited(exit_point)),
            // sotu[impl root.terminate]
            Vertex::Terminate => return Ok(Conclusion::Terminated),
            // uml[impl sm.pseudo.choice-dynamic-guards]
            // uml[impl sm.trans.guard-evaluation-time]
            // sotu[impl vp.branch-selection]
            Vertex::Choice(choice) => {
                let position = M::choice_parent(&choice);

                enter_path(machine, boundary, position, context).await?;

                target = machine.choice(choice, context).await?;
                boundary = choice_boundary::<M>(position, &target);

                for composite in exit_path::<M>(position, boundary) {
                    machine.composite_exit(composite, context).await?;
                }

                continue;
            }
            Vertex::Submachine(entry) => {
                return enter_submachine(
                    machine,
                    leaf,
                    history,
                    boundary,
                    Entrance::Entry(entry),
                    context,
                )
                .await;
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
///
/// A submachine state enters its child by default, as [`enter_submachine`]
/// does, and the configuration that `state` holds is not used.
async fn enter_state<M: Behavior>(
    machine: &mut M,
    leaf: &mut Option<M::State>,
    history: &mut M::History,
    boundary: Region<M>,
    state: M::State,
    context: &mut M::Context<'_, '_>,
) -> Result<Conclusion<M>, Interruption<M::Error>> {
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
        StateKind::Submachine => {
            enter_submachine(
                machine,
                leaf,
                history,
                boundary,
                Entrance::State(state),
                context,
            )
            .await
        }
    }
}

/// Makes the submachine state that `entrance` names the active leaf after the
/// entry of the composite states between `boundary` and the submachine state.
///
/// The composite states are the ones that contain the state of
/// [`Entrance::State`], or the ones that [`crate::Machine::submachine_parent`] gives
/// for [`Entrance::Entry`]. [`Behavior::submachine_enter`] enters the child.
///
/// The variant that holds the active leaf of the child exists only after the
/// child entered. The function writes it then. It does so also if a completion
/// function of the child failed, because the child is active in this case. If
/// the child ends the machine, the leaf stays as it is.
async fn enter_submachine<M: Behavior>(
    machine: &mut M,
    leaf: &mut Option<M::State>,
    history: &mut M::History,
    boundary: Region<M>,
    entrance: Entrance<M>,
    context: &mut M::Context<'_, '_>,
) -> Result<Conclusion<M>, Interruption<M::Error>> {
    let parent = match &entrance {
        Entrance::State(state) => state.parent(),
        Entrance::Entry(entry) => M::submachine_parent(entry),
    };

    enter_path(machine, boundary, parent, context).await?;

    match machine.submachine_enter(entrance, history, context).await {
        Ok(Entered::State(state)) => {
            *leaf = Some(state);

            Ok(Conclusion::Settled)
        }
        Ok(Entered::Terminated) => Ok(Conclusion::Terminated),
        Err(EnterFailure::Execution(error)) => Err(Interruption::Execution(error)),
        Err(EnterFailure::Completion { state, error }) => {
            *leaf = Some(state);

            Err(Interruption::Completion(error))
        }
    }
}
