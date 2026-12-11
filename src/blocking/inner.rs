use core::mem;

use crate::decision::Decided;
use crate::private::{EntryStep, ExitProgress, Mounts, TransitionPhase};
use crate::{Decision, StateTarget, Target, Termination};

use super::ext::{
    complete_level, leave_silently, merge_initial_entries_level, run_initial_effect_level,
};
use super::{IntoStateMachine, State, StateExt};

/// The storage and execution logic shared by the machine wrappers.
///
/// `termination` is `Some` exactly when the machine has terminated.
pub(crate) struct Inner<M: IntoStateMachine> {
    pub(crate) shared_storage: M,
    pub(crate) state: M::State,
    pub(crate) termination: Option<Termination<M::ExitPoint>>,
    /// Whether the configuration comes from
    /// [`Machine::initial`](crate::Machine::initial), so that initializing it
    /// takes the initial transition. A restored configuration does not.
    pub(crate) starts_from_initial: bool,
}

impl<M: IntoStateMachine> Inner<M> {
    /// Return a machine in [`Machine::initial`](crate::Machine::initial) that has
    /// run no action.
    pub(crate) fn new(shared_storage: M) -> Self {
        Self {
            shared_storage,
            state: M::initial().into_leaf(),
            termination: None,
            starts_from_initial: true,
        }
    }

    /// Run the entry actions of every level of the active leaf, outermost first.
    ///
    /// A configuration that comes from
    /// [`Machine::initial`](crate::Machine::initial) first runs the initial
    /// effect of the machine, and runs the initial effects of the composite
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
    pub(crate) fn init(&mut self, context: &mut M::Context<'_, '_>) {
        if self.termination.is_some() {
            return;
        }

        let leaf_depth = StateExt::<M>::depth(&mut self.state);
        let (vertex_depth, entries) = if self.starts_from_initial {
            if let Some(effect) = M::initial_effect() {
                self.shared_storage.call_effect(&effect, context);
            }

            let initial = M::initial();
            let vertex_depth = initial.vertex_depth(leaf_depth);
            let (_, _, entries) = initial.into_parts();

            (vertex_depth, entries)
        } else {
            (leaf_depth, <M::Mounts as Mounts<M>>::no_entries())
        };

        self.enter(leaf_depth, vertex_depth, entries, context);

        if self.starts_from_initial {
            self.run_completions(context);
        }
    }

    /// Dispatch `event`, carry out the deciding outcome and process the
    /// completion events of the resulting configuration.
    ///
    /// Returns the recorded termination if this call terminated the machine. A
    /// terminated machine returns `None` without dispatching.
    pub(crate) fn handle(
        &mut self,
        event: M::Event,
        context: &mut M::Context<'_, '_>,
    ) -> Option<&Termination<M::ExitPoint>> {
        if self.termination.is_some() {
            return None;
        }

        let decision = self.state.handle(&mut self.shared_storage, event, context);

        if self.carry_out(decision, context) {
            self.run_completions(context);
        }

        self.termination.as_ref()
    }

    /// Return a terminated machine to its initial state and initialize it again.
    ///
    /// Does nothing on a running machine.
    pub(crate) fn restart(&mut self, context: &mut M::Context<'_, '_>) {
        if self.termination.is_none() {
            return;
        }

        self.state = M::initial().into_leaf();
        self.termination = None;
        self.starts_from_initial = true;

        self.init(context);
    }

    /// Carry out `decision` and return whether it moved the machine to a state
    /// target.
    ///
    /// A decision that does not move to a state target either consumed the
    /// event or terminated the machine.
    fn carry_out(&mut self, decision: Decision<M>, context: &mut M::Context<'_, '_>) -> bool {
        let (decided, handler_depth) = decision.into_parts();

        match decided {
            Decided::Handled => false,
            Decided::Transition {
                target: Target::State(mut target),
                local: false,
                exits,
                ..
            } => {
                let (exit_levels, enter_levels) =
                    StateExt::<M>::transition_path(&mut self.state, &mut target, handler_depth);

                self.transition(target, exits, exit_levels, enter_levels, context);

                true
            }
            Decided::Transition {
                target: Target::State(mut target),
                local: true,
                exits,
                ..
            } => {
                let (exit_levels, enter_levels) = StateExt::<M>::local_transition_path(
                    &mut self.state,
                    &mut target,
                    handler_depth,
                );

                self.transition(target, exits, exit_levels, enter_levels, context);

                true
            }
            Decided::Transition {
                target: Target::ExitPoint(exit),
                exits,
                ..
            } => {
                self.terminate(exit, exits, context);

                false
            }
            Decided::Transition {
                target: Target::Terminate,
                exits,
                crossing_depth,
                ..
            } => {
                self.terminate_silently(exits, crossing_depth, context);

                false
            }
        }
    }

    /// Process the completion events of the active configuration until one of
    /// them moves the machine nowhere or the machine terminates.
    ///
    /// A non-final active leaf completes itself, and an active final leaf
    /// completes its superstate. A top-level final leaf completes the machine,
    /// which records [`Termination::Completed`] and runs no completion hook.
    /// Each completion transition to a state target raises the completion
    /// event of the configuration it reaches, so a chain of completion
    /// transitions runs to its end without a bound.
    fn run_completions(&mut self, context: &mut M::Context<'_, '_>) {
        while self.termination.is_none() {
            let leaf_depth = StateExt::<M>::depth(&mut self.state);
            let is_final = self.state.is_final();

            if is_final && leaf_depth == 1 {
                self.termination = Some(Termination::Completed);

                return;
            }

            let decision = complete_level::<M>(
                &mut self.state,
                &mut self.shared_storage,
                context,
                usize::from(is_final),
            );

            if !self.carry_out(decision, context) {
                return;
            }
        }
    }

    /// Move from the active leaf to `target`.
    ///
    /// Exit actions and effects run before the replacement, so exit actions see
    /// the local storage of the source, and entry actions run after it, so they
    /// see that of the target. The source stays alive until the end for the
    /// hooks that observe both states.
    fn transition(
        &mut self,
        mut target: StateTarget<M>,
        exits: <M::Mounts as Mounts<M>>::Exits,
        exit_levels: usize,
        enter_levels: usize,
        context: &mut M::Context<'_, '_>,
    ) {
        let leaf_depth = StateExt::<M>::depth(target.leaf_mut());
        let vertex_depth = target.vertex_depth(leaf_depth);
        let (mut target, _, entries) = target.into_parts();

        self.shared_storage
            .before_transition(&self.state, &target, context);

        let nesting = self
            .state
            .__internal_transition_nesting(&mut target, exit_levels);

        for level in 1..=nesting {
            self.state.__internal_transition_hook(
                &mut target,
                exit_levels,
                level,
                TransitionPhase::Before,
                &mut self.shared_storage,
                context,
            );
        }

        self.exit_with_effects(exits, exit_levels, context);

        let mut source = mem::replace(&mut self.state, target);

        self.enter(enter_levels, vertex_depth, entries, context);

        for level in (1..=nesting).rev() {
            source.__internal_transition_hook(
                &mut self.state,
                exit_levels,
                level,
                TransitionPhase::After,
                &mut self.shared_storage,
                context,
            );
        }

        self.shared_storage
            .after_transition(&source, &self.state, context);
    }

    /// Run the entry actions of the lowest `enter_levels` levels of the active
    /// leaf, outermost first.
    ///
    /// Between the entry action of a level and that of the level below, the
    /// level runs the initial effect or the entry effect that
    /// [`Mounts::entry_step`] selects for a target that names the node at
    /// `vertex_depth` and carries `entries`.
    fn enter(
        &mut self,
        enter_levels: usize,
        vertex_depth: usize,
        mut entries: <M::Mounts as Mounts<M>>::Entries,
        context: &mut M::Context<'_, '_>,
    ) {
        let leaf_depth = StateExt::<M>::depth(&mut self.state);

        for level in (0..enter_levels).rev() {
            self.state
                .enter_level(&mut self.shared_storage, context, level);

            let depth = leaf_depth - level;

            match <M::Mounts as Mounts<M>>::entry_step(&entries, depth, vertex_depth, leaf_depth) {
                EntryStep::Nothing => {}
                EntryStep::InitialEffect => {
                    merge_initial_entries_level::<M>(&mut self.state, &mut entries, level);
                    run_initial_effect_level::<M>(
                        &mut self.state,
                        &mut self.shared_storage,
                        context,
                        level,
                    );
                }
                EntryStep::EntryEffect => {
                    self.shared_storage
                        .__run_entry_effect(&mut entries, depth, context);
                }
            }
        }
    }

    /// Exit the lowest `exit_levels` levels of the active leaf, innermost
    /// first, running each effect of `exits` as soon as it is due.
    ///
    /// With `exit_levels` of `0` no exit action runs, and the effects due with
    /// every level active run.
    fn exit_with_effects(
        &mut self,
        mut exits: <M::Mounts as Mounts<M>>::Exits,
        exit_levels: usize,
        context: &mut M::Context<'_, '_>,
    ) {
        let leaf_depth = StateExt::<M>::depth(&mut self.state);
        let boundary_depth = leaf_depth - exit_levels;

        for exited in 0..exit_levels {
            let progress = progress(leaf_depth, exited, boundary_depth);

            self.run_due_effects(&mut exits, progress, context);
            self.state
                .exit_level(&mut self.shared_storage, context, exited);
        }

        let progress = progress(leaf_depth, exit_levels, boundary_depth);

        self.run_due_effects(&mut exits, progress, context);
    }

    /// Run the effects of `exits` that are due at `progress`.
    fn run_due_effects(
        &mut self,
        exits: &mut <M::Mounts as Mounts<M>>::Exits,
        progress: ExitProgress,
        context: &mut M::Context<'_, '_>,
    ) {
        while <M::Mounts as Mounts<M>>::has_due_exit(exits, progress) {
            self.shared_storage
                .__run_next_due_exit(exits, progress, context);
        }
    }

    /// Leave every level of the active leaf, run the effects of `exits` and
    /// record `exit` as the exit point that ended the machine.
    ///
    /// The state stays in place for inspection, and no transition hook fires
    /// because no target exists.
    fn terminate(
        &mut self,
        exit: M::ExitPoint,
        exits: <M::Mounts as Mounts<M>>::Exits,
        context: &mut M::Context<'_, '_>,
    ) {
        let levels = StateExt::<M>::depth(&mut self.state);

        self.exit_with_effects(exits, levels, context);
        self.termination = Some(Termination::Exited(exit));
    }

    /// Exit the levels below `crossing_depth`, run the effects of `exits`,
    /// release the mounted instances that are still held and record the
    /// termination through the terminate pseudostate.
    ///
    /// Without a `crossing_depth` every level stays active. The state stays in
    /// place for inspection. No exit action of a level that stays active and no
    /// transition hook runs.
    fn terminate_silently(
        &mut self,
        exits: <M::Mounts as Mounts<M>>::Exits,
        crossing_depth: Option<usize>,
        context: &mut M::Context<'_, '_>,
    ) {
        let leaf_depth = StateExt::<M>::depth(&mut self.state);
        let boundary_depth = crossing_depth.unwrap_or(leaf_depth);

        self.exit_with_effects(exits, leaf_depth - boundary_depth, context);

        leave_silently::<M>(&mut self.state, &mut self.shared_storage);

        self.termination = Some(Termination::Terminated);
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
