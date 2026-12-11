use core::mem;

use crate::decision::Decided;
use crate::private::{EntryStep, ExitProgress, Mounts, TransitionPhase};
use crate::{Decision, StateTarget, Target, Termination};

use super::ext::{
    after_completion_level, before_completion_level, complete_level, leave_silently,
    merge_initial_entries_level, run_initial_effect_level,
};
use super::{IntoStateMachine, State, StateExt};

/// The storage and execution logic shared by the awaitable machine wrappers.
///
/// `termination` is `Some` exactly when the machine has terminated. `pending`
/// records how far an initialization, transition, completion or termination
/// has progressed, so a future that is dropped while it awaits an action,
/// effect, hook or completion function leaves a record from which the next
/// call resumes the work.
pub(crate) struct Inner<M: IntoStateMachine> {
    pub(crate) shared_storage: M,
    pub(crate) state: M::State,
    pub(crate) termination: Option<Termination<M::ExitPoint>>,
    /// The state replaced by a transition, kept until its after-hooks ran.
    source: Option<M::State>,
    pending: Option<Pending<M>>,
    /// Whether the configuration comes from
    /// [`Machine::initial`](crate::Machine::initial), so that initializing it
    /// takes the initial transition. A restored configuration does not.
    starts_from_initial: bool,
}

/// The progress of an initialization, transition, completion or termination
/// whose actions, effects, hooks and completion functions have not all
/// completed.
///
/// Every counter counts completed calls. A call that was interrupted counts as
/// not completed and runs again from its start.
pub(crate) enum Pending<M: IntoStateMachine> {
    /// Running the initial effect of the machine while `machine_effect_due`,
    /// then entering the levels of the active leaf.
    Init {
        machine_effect_due: bool,
        entry: Entry<M>,
    },
    /// Moving from the active leaf to `target`.
    ///
    /// `target` is `Some` until all `exit_levels` levels are exited and the
    /// effects due by then have run. The state then holds the target and the
    /// source moves to [`Inner`]'s `source`.
    /// `leaf_depth` is the depth of the source leaf, and `exits` holds each
    /// effect until its handler completed.
    Transition {
        target: Option<M::State>,
        exits: <M::Mounts as Mounts<M>>::Exits,
        leaf_depth: usize,
        exit_levels: usize,
        exited: usize,
        entry: Entry<M>,
        nesting: usize,
        phase: Phase,
    },
    /// Processing the completion event of the node `level` levels above the
    /// active leaf, where level `0` is the leaf itself.
    Completion {
        level: usize,
        phase: CompletionPhase<M>,
    },
    /// Exiting the active leaf at `leaf_depth` down to `boundary_depth` and
    /// running the effects of `exits` before recording `termination`.
    ///
    /// A `silent` termination releases the mounted instances that are still
    /// active without running their exit actions.
    Terminate {
        termination: Termination<M::ExitPoint>,
        exits: <M::Mounts as Mounts<M>>::Exits,
        exited: usize,
        leaf_depth: usize,
        boundary_depth: usize,
        silent: bool,
    },
}

impl<M: IntoStateMachine> Pending<M> {
    /// Return the record of the work that carries out `decision` from the
    /// active leaf `state`, or `None` if the decision consumed its event.
    fn carry_out(state: &mut M::State, decision: Decision<M>) -> Option<Self> {
        let (decided, handler_depth) = decision.into_parts();

        match decided {
            Decided::Handled => None,
            Decided::Transition {
                target: Target::State(mut target),
                local,
                exits,
                ..
            } => {
                let (exit_levels, enter_levels) = if local {
                    StateExt::<M>::local_transition_path(state, &mut target, handler_depth)
                } else {
                    StateExt::<M>::transition_path(state, &mut target, handler_depth)
                };

                Some(Self::transition(
                    state,
                    target,
                    exits,
                    exit_levels,
                    enter_levels,
                ))
            }
            Decided::Transition {
                target: Target::ExitPoint(exit),
                exits,
                ..
            } => Some(Self::Terminate {
                termination: Termination::Exited(exit),
                exits,
                exited: 0,
                leaf_depth: StateExt::<M>::depth(state),
                boundary_depth: 0,
                silent: false,
            }),
            Decided::Transition {
                target: Target::Terminate,
                exits,
                crossing_depth,
                ..
            } => {
                let leaf_depth = StateExt::<M>::depth(state);

                // Only the levels below a crossed mount node are exited. The
                // levels that stay active run no exit action.
                Some(Self::Terminate {
                    termination: Termination::Terminated,
                    exits,
                    exited: 0,
                    leaf_depth,
                    boundary_depth: crossing_depth.unwrap_or(leaf_depth),
                    silent: true,
                })
            }
        }
    }

    /// Return the record of a transition from the active leaf `state` to
    /// `target` that runs the effects of `exits`.
    fn transition(
        state: &mut M::State,
        mut target: StateTarget<M>,
        exits: <M::Mounts as Mounts<M>>::Exits,
        exit_levels: usize,
        enter_levels: usize,
    ) -> Self {
        let leaf_depth = StateExt::<M>::depth(state);
        let target_depth = StateExt::<M>::depth(target.leaf_mut());
        let vertex_depth = target.vertex_depth(target_depth);
        let (mut target, _, entries) = target.into_parts();
        let nesting = state.__internal_transition_nesting(&mut target, exit_levels);

        Self::Transition {
            target: Some(target),
            exits,
            leaf_depth,
            exit_levels,
            exited: 0,
            entry: Entry::new(target_depth, vertex_depth, entries, enter_levels),
            nesting,
            phase: Phase::BeforeHook { completed: 0 },
        }
    }

    /// Return the record of the completion event that the configuration of
    /// the active leaf `state` raises once a change to it has finished.
    ///
    /// A non-final leaf completes itself, and a final leaf completes its
    /// superstate. A top-level final leaf completes the machine instead: it
    /// records [`Termination::Completed`] in `termination`, runs no completion
    /// hook and leaves no record.
    fn completion(
        state: &mut M::State,
        termination: &mut Option<Termination<M::ExitPoint>>,
    ) -> Option<Self> {
        let is_final = state.is_final();

        if is_final && StateExt::<M>::depth(state) == 1 {
            *termination = Some(Termination::Completed);

            return None;
        }

        Some(Self::Completion {
            level: usize::from(is_final),
            phase: CompletionPhase::BeforeHook { completed: 0 },
        })
    }
}

/// The sub-step of a pending transition.
pub(crate) enum Phase {
    /// Calling the root's `before_transition` hook as call `0`, then the
    /// internal hooks for the nesting levels `1..=nesting` as calls
    /// `1..=nesting`.
    BeforeHook { completed: usize },
    /// Exiting the levels of the source, innermost first, and running the
    /// effects that fall due on the way.
    Exiting,
    /// Entering the levels of the target, outermost first, and running the
    /// initial and entry effects on the way.
    Entering,
    /// Calling the internal hooks for the nesting levels `nesting..=1`, then
    /// the root's `after_transition` hook.
    AfterHook { completed: usize },
}

/// The sub-step of a pending completion.
pub(crate) enum CompletionPhase<M: IntoStateMachine> {
    /// Calling the root's `before_completion` hook as call `0`.
    BeforeHook { completed: usize },
    /// Calling the completion function of the completing node.
    Function,
    /// Calling the root's `after_completion` hook as call `0`, then carrying
    /// out `decision`, which the completion function returned.
    ///
    /// The decision is kept from the step that awaited the completion
    /// function, so an interrupted hook never runs the function again.
    AfterHook {
        completed: usize,
        decision: Decision<M>,
    },
}

/// The progress of entering the lowest levels of the active leaf, outermost
/// first.
///
/// Between the entry action of a level and that of the level below, the level
/// runs the initial effect or the entry effect that [`Mounts::entry_step`]
/// selects for a target that names the node at `vertex_depth` and carries
/// `entries`.
pub(crate) struct Entry<M: IntoStateMachine> {
    leaf_depth: usize,
    vertex_depth: usize,
    /// The entry effects of the target that have not completed.
    entries: <M::Mounts as Mounts<M>>::Entries,
    levels: usize,
    /// The number of completed entry actions.
    entered: usize,
    /// What the node entered last has yet to run.
    due: EntryStep,
}

impl<M: IntoStateMachine> Entry<M> {
    /// Return the record of an entry of `levels` levels that has run nothing.
    fn new(
        leaf_depth: usize,
        vertex_depth: usize,
        entries: <M::Mounts as Mounts<M>>::Entries,
        levels: usize,
    ) -> Self {
        Self {
            leaf_depth,
            vertex_depth,
            entries,
            levels,
            entered: 0,
            due: EntryStep::Nothing,
        }
    }

    /// Return whether every entry action and effect of the entry has completed.
    fn is_complete(&self) -> bool {
        // The entry ends with the leaf, which has neither an initial nor an
        // entry effect, so no effect is due once the last entry action
        // completed.
        self.entered == self.levels
    }

    /// Await the next entry action or effect and record it as completed.
    ///
    /// Must not be called on a complete record.
    async fn advance(
        &mut self,
        state: &mut M::State,
        shared_storage: &mut M,
        context: &mut M::Context<'_, '_>,
    ) {
        match self.due {
            EntryStep::Nothing => {
                let level = self.levels - 1 - self.entered;

                state.enter_level(shared_storage, context, level).await;
                self.entered += 1;
                self.due = <M::Mounts as Mounts<M>>::entry_step(
                    &self.entries,
                    self.leaf_depth - level,
                    self.vertex_depth,
                    self.leaf_depth,
                );

                // The entry effects that the initial target of the node
                // carries join the record in the same step that records the
                // entry action, so an interrupted effect resumes from the
                // record and never evaluates the target a second time.
                if self.due == EntryStep::InitialEffect {
                    merge_initial_entries_level::<M>(state, &mut self.entries, level);
                }
            }
            EntryStep::InitialEffect => {
                let level = self.levels - self.entered;

                run_initial_effect_level::<M>(state, shared_storage, context, level).await;
                self.due = EntryStep::Nothing;
            }
            EntryStep::EntryEffect => {
                let depth = self.leaf_depth - (self.levels - self.entered);

                shared_storage
                    .__run_entry_effect(&mut self.entries, depth, context)
                    .await;
                self.due = EntryStep::Nothing;
            }
        }
    }
}

impl<M: IntoStateMachine> Inner<M> {
    /// Return a machine in [`Machine::initial`](crate::Machine::initial) that has
    /// run no action.
    pub(crate) fn new(shared_storage: M) -> Self {
        Self {
            shared_storage,
            state: M::initial().into_leaf(),
            termination: None,
            source: None,
            pending: None,
            starts_from_initial: true,
        }
    }

    /// Assemble a machine from recorded parts that has run no action and has
    /// no pending work.
    ///
    /// The parts are not checked against each other, so the machine is only as
    /// consistent as its source.
    #[cfg(feature = "serde")]
    pub(crate) fn from_parts(
        shared_storage: M,
        state: M::State,
        termination: Option<Termination<M::ExitPoint>>,
    ) -> Self {
        Self {
            shared_storage,
            state,
            termination,
            source: None,
            pending: None,
            starts_from_initial: false,
        }
    }

    /// Complete any pending work, then await the entry actions of every level
    /// of the active leaf, outermost first.
    ///
    /// A configuration that comes from
    /// [`Machine::initial`](crate::Machine::initial) first awaits the initial
    /// effect of the machine, and awaits the initial effects of the composite
    /// nodes it is entered through and the entry effects that the initial
    /// target carries. A restored configuration runs no initial or entry
    /// effect.
    ///
    /// A configuration that comes from
    /// [`Machine::initial`](crate::Machine::initial) then processes the
    /// completion events of the entered configuration. A restored
    /// configuration runs no completion.
    ///
    /// Runs no actions on a terminated machine.
    pub(crate) async fn init(&mut self, context: &mut M::Context<'_, '_>) {
        self.drive_pending(context).await;

        if self.termination.is_some() {
            return;
        }

        self.begin_init();
        self.drive_pending(context).await;
    }

    /// Complete any pending work, then dispatch `event`, carry out the deciding
    /// outcome and process the completion events of the resulting
    /// configuration.
    ///
    /// Returns the termination record if this call's event terminated the
    /// machine. A terminated machine returns `None` without dispatching, and so
    /// does a call that only completed pending work that terminated it.
    ///
    /// No record exists while the event is dispatched, so an interrupted
    /// dispatch loses the event and leaves nothing to resume.
    pub(crate) async fn handle(
        &mut self,
        event: M::Event,
        context: &mut M::Context<'_, '_>,
    ) -> Option<&Termination<M::ExitPoint>> {
        self.drive_pending(context).await;

        if self.termination.is_some() {
            return None;
        }

        let decision =
            StateExt::<M>::handle(&mut self.state, &mut self.shared_storage, event, context).await;

        self.pending = Pending::carry_out(&mut self.state, decision);
        self.drive_pending(context).await;

        self.termination.as_ref()
    }

    /// Complete any pending work, then return a terminated machine to its
    /// initial state and initialize it again.
    ///
    /// Does nothing else on a running machine.
    pub(crate) async fn restart(&mut self, context: &mut M::Context<'_, '_>) {
        self.drive_pending(context).await;

        if self.termination.is_none() {
            return;
        }

        self.state = M::initial().into_leaf();
        self.termination = None;
        self.starts_from_initial = true;

        self.begin_init();
        self.drive_pending(context).await;
    }

    /// Return whether an initialization, transition, completion or termination
    /// that a dropped future interrupted is still recorded as pending.
    pub(crate) fn is_pending(&self) -> bool {
        self.pending.is_some()
    }

    /// Complete any pending work without dispatching an event.
    ///
    /// Returns the termination record if the completed work terminated or
    /// completed the machine, and `None` otherwise, including when nothing was
    /// pending and on a machine that was terminated before the call.
    pub(crate) async fn resume(
        &mut self,
        context: &mut M::Context<'_, '_>,
    ) -> Option<&Termination<M::ExitPoint>> {
        let was_terminated = self.termination.is_some();

        self.drive_pending(context).await;

        if was_terminated {
            None
        } else {
            self.termination.as_ref()
        }
    }

    /// Record an initialization of every level of the active leaf.
    fn begin_init(&mut self) {
        let leaf_depth = StateExt::<M>::depth(&mut self.state);
        let (vertex_depth, entries) = if self.starts_from_initial {
            let initial = M::initial();
            let vertex_depth = initial.vertex_depth(leaf_depth);
            let (_, _, entries) = initial.into_parts();

            (vertex_depth, entries)
        } else {
            (leaf_depth, <M::Mounts as Mounts<M>>::no_entries())
        };

        self.pending = Some(Pending::Init {
            machine_effect_due: self.starts_from_initial,
            entry: Entry::new(leaf_depth, vertex_depth, entries, leaf_depth),
        });
    }

    /// Carry the pending work out to completion, one action, effect, hook or
    /// completion function at a time.
    ///
    /// Each iteration either awaits exactly one action, effect, hook or
    /// completion function and then records it as completed, or advances the
    /// record without awaiting. The record therefore never claims a call that
    /// has not completed, and a call that is interrupted runs again from its
    /// start on the next drive.
    pub(crate) async fn drive_pending(&mut self, context: &mut M::Context<'_, '_>) {
        // The record, the state and the storage are borrowed apart, because an
        // effect is awaited while the record that holds it is borrowed.
        let Self {
            shared_storage,
            state,
            termination,
            source,
            pending: slot,
            starts_from_initial,
        } = self;

        while let Some(pending) = slot {
            match pending {
                Pending::Init {
                    machine_effect_due,
                    entry,
                } => {
                    if *machine_effect_due {
                        if let Some(effect) = M::initial_effect() {
                            shared_storage.call_effect(&effect, context).await;
                        }

                        *machine_effect_due = false;
                    } else if !entry.is_complete() {
                        entry.advance(state, shared_storage, context).await;
                    } else if *starts_from_initial {
                        // The step that finishes the entry records the
                        // completion, so a dropped future cannot lose the
                        // completion event in between.
                        *slot = Pending::completion(state, termination);
                    } else {
                        *slot = None;
                    }
                }
                Pending::Transition {
                    target,
                    exits,
                    leaf_depth,
                    exit_levels,
                    exited,
                    entry,
                    nesting,
                    phase,
                } => match phase {
                    Phase::BeforeHook { completed } if *completed == 0 => {
                        // The target stays in the record until every exit
                        // action completed, which follows the before-hooks.
                        if let Some(target) = target {
                            shared_storage
                                .before_transition(state, target, context)
                                .await;
                        }

                        *completed += 1;
                    }
                    Phase::BeforeHook { completed } if *completed <= *nesting => {
                        if let Some(target) = target {
                            state
                                .__internal_transition_hook(
                                    target,
                                    *exit_levels,
                                    *completed,
                                    TransitionPhase::Before,
                                    shared_storage,
                                    context,
                                )
                                .await;
                        }

                        *completed += 1;
                    }
                    Phase::BeforeHook { .. } => *phase = Phase::Exiting,
                    Phase::Exiting => {
                        let progress = progress(*leaf_depth, *exited, *leaf_depth - *exit_levels);

                        if <M::Mounts as Mounts<M>>::has_due_exit(exits, progress) {
                            shared_storage
                                .__run_next_due_exit(exits, progress, context)
                                .await;
                        } else if *exited < *exit_levels {
                            state.exit_level(shared_storage, context, *exited).await;
                            *exited += 1;
                        } else {
                            // Exit actions saw the source, and entry actions
                            // see the target, so the swap sits between the two.
                            if let Some(target) = target.take() {
                                *source = Some(mem::replace(state, target));
                            }

                            *phase = Phase::Entering;
                        }
                    }
                    Phase::Entering if !entry.is_complete() => {
                        entry.advance(state, shared_storage, context).await;
                    }
                    Phase::Entering => *phase = Phase::AfterHook { completed: 0 },
                    Phase::AfterHook { completed } if *completed < *nesting => {
                        // The source left the state in the swap, which
                        // precedes the after-hooks.
                        if let Some(source) = source {
                            source
                                .__internal_transition_hook(
                                    state,
                                    *exit_levels,
                                    *nesting - *completed,
                                    TransitionPhase::After,
                                    shared_storage,
                                    context,
                                )
                                .await;
                        }

                        *completed += 1;
                    }
                    Phase::AfterHook { completed } if *completed == *nesting => {
                        if let Some(source) = source {
                            shared_storage
                                .after_transition(source, state, context)
                                .await;
                        }

                        *completed += 1;
                    }
                    Phase::AfterHook { .. } => {
                        *source = None;
                        *slot = Pending::completion(state, termination);
                    }
                },
                Pending::Completion { level, phase } => match phase {
                    CompletionPhase::BeforeHook { completed } if *completed == 0 => {
                        before_completion_level::<M>(state, shared_storage, context, *level).await;
                        *completed += 1;
                    }
                    CompletionPhase::BeforeHook { .. } => *phase = CompletionPhase::Function,
                    CompletionPhase::Function => {
                        let decision =
                            complete_level::<M>(state, shared_storage, context, *level).await;

                        *phase = CompletionPhase::AfterHook {
                            completed: 0,
                            decision,
                        };
                    }
                    CompletionPhase::AfterHook { completed, .. } if *completed == 0 => {
                        after_completion_level::<M>(state, shared_storage, context, *level).await;
                        *completed += 1;
                    }
                    CompletionPhase::AfterHook { .. } => {
                        if let Some(Pending::Completion {
                            phase: CompletionPhase::AfterHook { decision, .. },
                            ..
                        }) = slot.take()
                        {
                            *slot = Pending::carry_out(state, decision);
                        }
                    }
                },
                Pending::Terminate {
                    exits,
                    exited,
                    leaf_depth,
                    boundary_depth,
                    silent,
                    ..
                } => {
                    let progress = progress(*leaf_depth, *exited, *boundary_depth);

                    if <M::Mounts as Mounts<M>>::has_due_exit(exits, progress) {
                        shared_storage
                            .__run_next_due_exit(exits, progress, context)
                            .await;
                    } else if *exited < *leaf_depth - *boundary_depth {
                        state.exit_level(shared_storage, context, *exited).await;
                        *exited += 1;
                    } else {
                        if *silent {
                            leave_silently::<M>(state, shared_storage);
                        }

                        if let Some(Pending::Terminate {
                            termination: reached,
                            ..
                        }) = slot.take()
                        {
                            *termination = Some(reached);
                        }
                    }
                }
            }
        }
    }
}

/// Return the progress of a transition of the root that has exited `exited`
/// levels of a leaf at `leaf_depth` and keeps the levels down to
/// `boundary_depth` active.
fn progress(leaf_depth: usize, exited: usize, boundary_depth: usize) -> ExitProgress {
    ExitProgress {
        active_depth: leaf_depth - exited,
        boundary_depth,
        // The root has no enclosing machine whose effect could lie further out.
        outermost: true,
    }
}
