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
//! behavior of the leaf. A transition that can end at an exit point or go on
//! to a choice does not remove the exited leaf at this time. The leaf stays in
//! the slot, but it is not active. See [`exit_below`].
//!
//! Selection finishes before execution starts. Selection calls only the
//! handlers of the states, and it changes no configuration.

mod exit;

use core::ops::ControlFlow;

use crate::awaitable::Behavior;
use crate::child::{abandon_kept, discard_leaf, drop_kept_submachine};
use crate::planner::{
    Answerer, Conclusion, Interruption, Kind, Recovery, Region, Resumption, Selection,
    SelectionFailure, StepFailure, Stepped, WalkEnd, boundary, choice_boundary, completion_target,
    entry_path, exit_path, failed, finish_recovery, restore, vertex_region,
};
use crate::submachine::{DispatchFailure, Dispatched, EnterFailure, Entered, Entrance};
use crate::target::Vertex;
use crate::{CompositeNode, Outcome, StateKind, StateNode, Target};

pub(crate) use self::exit::exit_all;
use self::exit::{exit_below, exit_for_continuation};

/// How the entry of a submachine state ended: with the conclusion of the
/// segment, or with the target of the continuation after the child left through
/// an exit point.
type Entry<M> = ControlFlow<Conclusion<M>, Target<M>>;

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
/// does not change the configuration. If no state answers, the function returns
/// [`Selection::Discarded`].
///
/// A final state has no outgoing transition, so the function does not call
/// [`Behavior::state_event`] if `leaf` is a final state. The offer then starts
/// at the composite state that contains the final state.
///
/// If a handler returns an error, the selection calls no further handler and
/// returns the error. The leaf state is the same as before the call.
///
/// The selection reports the kind of the transition and the state that
/// answered. It does not check whether a local transition is well-formed,
/// because that check is a part of the execution.
///
/// The function borrows the event, so the caller still has it. A caller that
/// runs a submachine needs it after the selection if its parent refuses the
/// transition.
pub(crate) async fn select<M: Behavior>(
    machine: &mut M,
    leaf: &mut M::State,
    event: &M::Event,
    context: &mut M::Context<'_, '_>,
) -> Result<Selection<M>, M::Error> {
    // The state that answered last. The composite state of its region is the
    // next state that the event goes to.
    let mut answerer = Answerer::Leaf(leaf.parent());

    // uml[impl sm.meta.final-state-no-outgoing]
    let mut outcome = match leaf.kind() {
        StateKind::Final => Outcome::Unhandled,
        StateKind::Simple | StateKind::Submachine => {
            machine.state_event(leaf, event, context).await?
        }
    };

    loop {
        match outcome {
            // If the guards of a state leave no valid path, its handler
            // returns this answer. The transition is then disabled, and the
            // offer continues.
            // uml[impl sm.pseudo.compound-transition-disabled]
            Outcome::Unhandled => {}
            // uml[impl sm.trans.internal-kind]
            // uml[impl sm.meta.internal-self-loop]
            // sotu[impl am.entry-behavior]
            Outcome::Handled => return Ok(Selection::Consumed),
            // A state that defers ends the selection, so it hides the answer
            // of each state that contains it. The caller stores the event
            // without a copy.
            // sotu[impl vp.deferred-storage]
            // uml[impl sm.evt.discard-unmatched-event]
            // uml[impl sm.evt.deferred-triggers]
            Outcome::Defer => return Ok(Selection::Deferred),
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
        outcome = machine.composite_event(composite, event, context).await?;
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
/// effect, and it returns [`Conclusion::Exited`], with the exited leaf in
/// `leaf`.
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

// sotu[impl error.recovery+1]
/// Deals with the failure `error` of a behavior during a transition.
///
/// The function first drops what is left of the configuration, innermost
/// first. This drops its data and runs no exit behavior. It then asks
/// [`Behavior::recovery`] for a target. Without one, the machine is poisoned.
/// With one, the function enters the target from the top region. Entry
/// behaviors and the effect of the target run as in an initial transition, and
/// the completion events follow.
///
/// The machine stays without a configuration while the target is entered. A
/// failure of a behavior in this transition, or in a completion transition
/// after it, drops the configuration that the transition entered, innermost
/// first. The machine is then poisoned, and the failure that it reports is the
/// error of that behavior.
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
    // sotu[impl error.execution]
    // A failed step leaves no configuration, also if the failing function was
    // the entry behavior of the new leaf. This drops the data of the leaf, and
    // the child of a submachine state with it. The drop comes first, so that
    // the recovery function sees no leaf of the failed configuration.
    discard_leaf(machine, leaf);

    let target = machine.recovery(&error, context).await;

    let Some(target) = target else {
        return Ok(Recovery::Poisoned(error));
    };

    let result = match enter_segment(machine, leaf, history, None, target, context).await {
        Ok(conclusion) => settle(machine, leaf, history, conclusion, context).await,
        Err(interruption) => Err(interruption),
    };

    finish_recovery(machine, leaf, error, result)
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
///
/// A transition to an exit point runs to its end, whether the machine is a root
/// or the child of a submachine state. The conclusion [`Conclusion::Exited`]
/// carries the exit point, and the parent maps it afterwards.
pub(crate) async fn step<M: Behavior>(
    machine: &mut M,
    leaf: &mut Option<M::State>,
    history: &mut M::History,
    event: M::Event,
    context: &mut M::Context<'_, '_>,
) -> Result<Stepped<M>, StepFailure<M>> {
    // The check is here and not in `offer`, so that a machine without a
    // submachine state does not contain the call. The pattern gives such a
    // machine smaller code than a comparison with `==`.
    let event = if leaf
        .as_ref()
        .is_some_and(|state| matches!(state.kind(), StateKind::Submachine))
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

    match select(machine, state, &event, context).await {
        Ok(Selection::Discarded) => Ok(Stepped::Discarded(event)),
        Ok(Selection::Consumed) => Ok(Stepped::Consumed),
        Ok(Selection::Deferred) => Ok(Stepped::Deferred(event)),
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
        Err(error) => Err(StepFailure::Selection(SelectionFailure { error, event })),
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
/// and the submachine state stays active. [`settle_recovered`] then raises the
/// completion event of the submachine state.
///
/// If the child left through an exit point, the child finished its transition
/// already, and it has no configuration. The function runs the transition from
/// the submachine state to the target that the continuation of this machine
/// returned, with the exits that [`exit_for_continuation`] says.
async fn offer<M: Behavior>(
    machine: &mut M,
    leaf: &mut Option<M::State>,
    history: &mut M::History,
    event: M::Event,
    context: &mut M::Context<'_, '_>,
) -> ControlFlow<Result<Stepped<M>, StepFailure<M>>, M::Event> {
    let Some(state) = leaf.as_ref() else {
        return ControlFlow::Continue(event);
    };

    match machine.submachine_dispatch(state, event, context).await {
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
        Ok(Dispatched::Exited { target }) => {
            let result = match exit_for_continuation(machine, leaf, history, &target, context).await
            {
                Ok(boundary) => {
                    enter_segment(machine, leaf, history, boundary, target, context).await
                }
                Err(error) => Err(Interruption::Execution(error)),
            };
            let result = match result {
                Ok(conclusion) => settle(machine, leaf, history, conclusion, context).await,
                Err(interruption) => Err(interruption),
            };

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
            let failure = settle_recovered(machine, leaf, history, error, context).await;

            ControlFlow::Break(Err(failure))
        }
        Err(DispatchFailure::Terminated(error)) => ControlFlow::Break(Err(StepFailure::Execution(
            Recovery::Ended(error, Conclusion::Terminated),
        ))),
    }
}

/// Raises the completion event of the submachine state whose child recovered,
/// and returns the failure of the step. `error` is the failure of the child.
///
/// The recovery target of the child can be a final state of its top region,
/// which completes the submachine state. If a behavior fails in the completion
/// transition, this machine applies [`recover`] with the error of that
/// behavior, and the step reports this error.
// The function is separate from `offer`, as in the blocking driver.
async fn settle_recovered<M: Behavior>(
    machine: &mut M,
    leaf: &mut Option<M::State>,
    history: &mut M::History,
    error: M::Error,
    context: &mut M::Context<'_, '_>,
) -> StepFailure<M> {
    match settle(machine, leaf, history, Conclusion::Settled, context).await {
        // The completion transition is a transition of this machine, which did
        // not recover yet. The error of the child gives way to the new one.
        Err(Interruption::Execution(error)) => {
            failed(recover(machine, leaf, history, error, context).await)
        }
        result => failed(finish_recovery(machine, leaf, error, result)),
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
/// Runs the initial compound transition of the machine.
///
/// The transition starts in the top region and leaves the active leaf in
/// `leaf`. If it ends at the terminate pseudostate, `leaf` is `None`. If it
/// ends at an exit point, `leaf` is as [`Conclusion::Exited`] says.
pub(crate) async fn initialize<M: Behavior>(
    machine: &mut M,
    leaf: &mut Option<M::State>,
    history: &mut M::History,
    context: &mut M::Context<'_, '_>,
) -> Result<Conclusion<M>, Interruption<M::Error>> {
    enter_segment(machine, leaf, history, None, M::initial(), context).await
}

// uml[impl sm.core.region-activation-time]
/// Runs a segment of a transition that enters `target` from inside `boundary`.
///
/// [`walk_segment`] runs the segment up to the state that it enters, or up to
/// the vertex that ends the machine. The function then enters this state, so it
/// is the part of the segment that changes `leaf`.
///
/// The caller gives a `leaf` that is not active, except for a direct transition
/// to the terminate pseudostate, which exits no state. A `leaf` that is not
/// active holds the leaf that the transition exited and keeps, as
/// [`exit_below`] says, or `None`. No function of the machine receives it. The
/// segment that enters the next leaf drops it before the entry behavior of that
/// leaf. A segment that reaches an exit point does not change it. If a function
/// fails, the kept leaf drops before the function returns. If the segment
/// reaches terminate, a kept submachine state drops before the function
/// returns. Neither drop discards a submachine, so the record of the submachine
/// stays. If the
/// caller drops the future, the guard of the wrapper resets each submachine
/// field, so no field keeps an exited leaf.
///
/// A submachine state enters its child, as [`enter_submachine`] does. If the
/// child leaves through an exit point during this entry, the transition from the
/// submachine state to the target of the continuation runs as the next segment,
/// with the exits that [`exit_for_continuation`] says.
pub(crate) async fn enter_segment<M: Behavior>(
    machine: &mut M,
    leaf: &mut Option<M::State>,
    history: &mut M::History,
    mut boundary: Region<M>,
    mut target: Target<M>,
    context: &mut M::Context<'_, '_>,
) -> Result<Conclusion<M>, Interruption<M::Error>> {
    // A direct transition to terminate exits no state, so its leaf is active.
    let direct_terminate = matches!(target.vertex(), Vertex::Terminate);

    loop {
        let (position, end) =
            walk_segment(machine, leaf, history, boundary, target, context).await?;

        // The walk drops the kept leaf only if a function fails, so a kept
        // submachine state drops here if the segment reaches terminate.
        if !direct_terminate && matches!(end, WalkEnd::Terminate) {
            drop_kept_submachine::<M>(leaf);
        }

        // Only the entrance of a submachine state leaves the `match`, so that
        // the function has one call of `enter_submachine`, which keeps the code
        // small.
        let entrance = match end {
            WalkEnd::State(state) => {
                return enter_state(machine, leaf, position, state, context).await;
            }
            WalkEnd::Submachine(entrance) => entrance,
            // sotu[impl submachine.record]
            // The parent of this machine keeps the leaf in `leaf` as the
            // record.
            WalkEnd::Exit(exit_point) => return Ok(Conclusion::Exited(exit_point)),
            WalkEnd::Terminate => return Ok(Conclusion::Terminated),
        };

        // The continuation of the submachine state runs in this loop, so the
        // stack does not grow if it enters a submachine state whose child
        // leaves at once.
        target = match enter_submachine(machine, leaf, position, entrance, context).await? {
            ControlFlow::Break(conclusion) => return Ok(conclusion),
            ControlFlow::Continue(target) => target,
        };
        boundary = exit_for_continuation(machine, leaf, history, &target, context).await?;
    }
}

/// Runs a segment of a transition up to its end, and returns the end with the
/// boundary of the last segment.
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
/// are already exited. The segment then runs the effect and ends with
/// [`WalkEnd::Exit`].
///
/// The function does not enter the state at the end of the segment.
/// [`enter_segment`] does this. The function changes `leaf` only if a function
/// fails. It then drops the kept leaf at once, so that the leaf drops before the
/// target that the segment did not enter.
async fn walk_segment<M: Behavior>(
    machine: &mut M,
    leaf: &mut Option<M::State>,
    history: &mut M::History,
    mut boundary: Region<M>,
    mut target: Target<M>,
    context: &mut M::Context<'_, '_>,
) -> Result<(Region<M>, WalkEnd<M>), M::Error> {
    loop {
        // sotu[impl root.exit-point]
        // uml[impl sm.core.transitive-vertices]
        if matches!(target.vertex(), Vertex::Exit(_)) {
            for composite in exit_path::<M>(boundary, None) {
                abandon_kept::<M, _, _>(machine.composite_exit(composite, context).await, leaf)?;
            }
        }

        let (vertex, effect) = target.into_parts();

        // uml[impl sm.entry.entry-after-effect]
        // uml[impl sm.trans.effect-before-composite-entry]
        // uml[impl sm.evt.effect-at-common-ancestor]
        if let Some(effect) = effect {
            let applied = machine.effect(effect, context).await;

            // A direct transition to terminate exits no state, so its leaf is
            // active.
            match vertex {
                Vertex::Terminate => applied?,
                _ => abandon_kept::<M, _, _>(applied, leaf)?,
            }
        }

        match vertex {
            Vertex::State(state) if matches!(state.kind(), StateKind::Submachine) => {
                return Ok((boundary, WalkEnd::Submachine(Entrance::State(state))));
            }
            Vertex::State(state) => return Ok((boundary, WalkEnd::State(state))),
            Vertex::Composite(composite) => {
                abandon_kept::<M, _, _>(
                    enter_path(machine, boundary, composite.parent(), context).await,
                    leaf,
                )?;
                abandon_kept::<M, _, _>(machine.composite_entry(composite, context).await, leaf)?;

                // uml[impl sm.entry.composite-default-entry]
                // uml[impl sm.core.region-default-activation]
                // uml[impl sm.pseudo.initial-pseudostate-start]
                boundary = Some(composite);
                target = composite.initial();

                continue;
            }
            // A history target enters its composite state and then runs the
            // segment that `restore` gives from inside it. A transition from
            // inside the composite state has the composite state as its
            // boundary, so the composite state stays active and runs neither
            // its exit nor its entry behavior.
            Vertex::History(composite) => {
                abandon_kept::<M, _, _>(
                    enter_path(machine, boundary, Some(composite), context).await,
                    leaf,
                )?;

                boundary = Some(composite);

                match restore::<M>(composite, history) {
                    Resumption::Target(next) => {
                        target = next;

                        continue;
                    }
                    Resumption::Child(state) => {
                        return Ok((boundary, WalkEnd::Submachine(Entrance::Restored(state))));
                    }
                }
            }
            Vertex::Exit(exit_point) => return Ok((boundary, WalkEnd::Exit(exit_point))),
            // sotu[impl root.terminate]
            Vertex::Terminate => return Ok((boundary, WalkEnd::Terminate)),
            // uml[impl sm.pseudo.choice-dynamic-guards]
            // uml[impl sm.trans.guard-evaluation-time]
            // sotu[impl vp.branch-selection]
            Vertex::Choice(choice) => {
                let position = M::choice_parent(&choice);

                abandon_kept::<M, _, _>(
                    enter_path(machine, boundary, position, context).await,
                    leaf,
                )?;

                target = abandon_kept::<M, _, _>(machine.choice(choice, context).await, leaf)?;

                boundary = choice_boundary::<M>(position, &target);

                for composite in exit_path::<M>(position, boundary) {
                    abandon_kept::<M, _, _>(
                        machine.composite_exit(composite, context).await,
                        leaf,
                    )?;
                }

                continue;
            }
            Vertex::Submachine(entry) => {
                return Ok((boundary, WalkEnd::Submachine(Entrance::Entry(entry))));
            }
        }
    }
}

/// Runs the transition from the top region of a child that `resumption` names.
///
/// A child that is a submachine state at its record is entered directly. The
/// composite states that contain it are entered first.
pub(crate) async fn enter_resumption<M: Behavior>(
    machine: &mut M,
    leaf: &mut Option<M::State>,
    history: &mut M::History,
    resumption: Resumption<M>,
    context: &mut M::Context<'_, '_>,
) -> Result<Conclusion<M>, Interruption<M::Error>> {
    let (boundary, target) = match resumption {
        Resumption::Target(target) => (None, target),
        Resumption::Child(state) => {
            let entrance = Entrance::Restored(state);

            match enter_submachine(machine, leaf, None, entrance, context).await? {
                ControlFlow::Break(conclusion) => return Ok(conclusion),
                ControlFlow::Continue(target) => (
                    exit_for_continuation(machine, leaf, history, &target, context).await?,
                    target,
                ),
            }
        }
    };

    enter_segment(machine, leaf, history, boundary, target, context).await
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
// sotu[impl state.data+1]
/// Makes `state` the active leaf after the entry of the composite states
/// between `boundary` and `state`.
///
/// The leaf holds the data that `state` carries from the moment it is active,
/// so the entry behavior and each later function of the state receive it.
///
/// A final state has no behavior, so its entry runs no function.
///
/// The caller does not call the function for a submachine state.
/// [`enter_submachine`] enters one.
async fn enter_state<M: Behavior>(
    machine: &mut M,
    leaf: &mut Option<M::State>,
    boundary: Region<M>,
    state: M::State,
    context: &mut M::Context<'_, '_>,
) -> Result<Conclusion<M>, Interruption<M::Error>> {
    abandon_kept::<M, _, _>(
        enter_path(machine, boundary, state.parent(), context).await,
        leaf,
    )?;

    // The assignment drops a leaf that the transition kept.
    let state = leaf.insert(state);

    if state.kind() == StateKind::Simple {
        machine.state_entry(state, context).await?;
    }

    Ok(Conclusion::Settled)
}

/// Makes the submachine state that `entrance` names the active leaf after the
/// entry of the composite states between `boundary` and the submachine state.
///
/// The composite states are the ones that contain the state of
/// [`Entrance::State`] or [`Entrance::Restored`], or the ones that
/// [`crate::Machine::submachine_parent`] gives for [`Entrance::Entry`].
/// [`Behavior::submachine_enter`] enters the child.
///
/// The leaf of this machine is the submachine state only after the child
/// entered. The function writes it then. It does so also if a completion
/// function of the child failed, because the child is active in this case. If
/// the child ends the machine, the leaf stays as it is.
///
/// The function returns [`ControlFlow::Break`] with the conclusion of the
/// segment. If the child left through an exit point while the parent entered it,
/// the function makes the submachine state the leaf and returns
/// [`ControlFlow::Continue`] with the target of the continuation. The caller
/// runs that transition.
async fn enter_submachine<M: Behavior>(
    machine: &mut M,
    leaf: &mut Option<M::State>,
    boundary: Region<M>,
    entrance: Entrance<M>,
    context: &mut M::Context<'_, '_>,
) -> Result<Entry<M>, Interruption<M::Error>> {
    let parent = match &entrance {
        Entrance::State(state) | Entrance::Restored(state) => state.parent(),
        Entrance::Entry(entry) => M::submachine_parent(entry),
    };

    abandon_kept::<M, _, _>(enter_path(machine, boundary, parent, context).await, leaf)?;

    // A leaf that the transition kept drops before the entry behavior.
    *leaf = None;

    match machine.submachine_enter(entrance, context).await {
        Ok(Entered::State(state)) => {
            *leaf = Some(state);

            Ok(ControlFlow::Break(Conclusion::Settled))
        }
        Ok(Entered::Exited { state, target }) => {
            *leaf = Some(state);

            Ok(ControlFlow::Continue(target))
        }
        Ok(Entered::Terminated) => Ok(ControlFlow::Break(Conclusion::Terminated)),
        Err(EnterFailure::Execution(error)) => Err(Interruption::Execution(error)),
        Err(EnterFailure::Completion { state, error }) => {
            *leaf = Some(state);

            Err(Interruption::Completion(error))
        }
    }
}
