//! The end of a transition: completion events and the failure of behaviors.

use super::super::description::{Answer, Name, Target};
use super::super::observation::{Call, CallKind, Termination};
use super::super::vertex::VertexKind;
use super::run::{Finish, Reached, Role, Run};

/// What the completion event of the active leaf does.
enum CompletionEvent {
    Stable,
    Ended,
    Completed,
    Failed(Call),
    Transition { source: Name, target: Target },
}

impl Run<'_> {
    /// Processes the completion events after a segment until the configuration
    /// is stable, the machine ends or a function fails.
    pub(super) fn settle(&mut self, mut reached: Result<Reached, Call>) -> Finish {
        loop {
            match reached {
                Err(error) => return self.fail(error),
                Ok(Reached::Ended) => return Finish::Ended,
                Ok(Reached::CompletionFailed(error)) => return Finish::Completion(error),
                Ok(Reached::Left(exit_point)) => return Finish::Left(exit_point, None),
                Ok(Reached::Settled) => {}
            }

            match self.completion_event() {
                CompletionEvent::Stable => return Finish::Stable,
                CompletionEvent::Ended => return Finish::Ended,
                CompletionEvent::Completed => return Finish::Completed,
                CompletionEvent::Failed(error) => return Finish::Completion(error),
                CompletionEvent::Transition { source, target } => {
                    let depth = self.boundary_depth(source, false, &target);

                    self.record_step(depth, &target);
                    reached = self.segment(depth, &target);
                }
            }
        }
    }

    /// Raises the completion event of the active leaf.
    ///
    /// A simple state raises its own. A final state raises the event of the
    /// composite state that contains it. If it lies in the top region, it ends
    /// a root machine, and it completes the submachine state of a child. A
    /// submachine state raises its own event once its child is in such a final
    /// state. The completion function of the receiver runs once and the event
    /// is then consumed, whatever the function answers.
    fn completion_event(&mut self) -> CompletionEvent {
        let description = self.description;
        let leaf_index = self.active.len() - 1;
        let leaf = description.vertex(self.active[leaf_index].name);
        let (receiver_index, receiver) = match (leaf.kind, leaf.parent) {
            (VertexKind::Simple, _) => (leaf_index, leaf),
            (VertexKind::Submachine, _) if self.child_is_complete(leaf.name) => (leaf_index, leaf),
            (VertexKind::Submachine, _) => return CompletionEvent::Stable,
            (VertexKind::Final, None) if self.role == Role::Root => {
                self.end(Termination::Completed);

                return CompletionEvent::Ended;
            }
            (VertexKind::Final, None) => {
                self.completed = true;

                return CompletionEvent::Completed;
            }
            (VertexKind::Final, Some(parent)) => (leaf_index - 1, description.vertex(parent)),
            (VertexKind::Composite | VertexKind::Choice, _) => {
                panic!(
                    "the active leaf `{}` is a composite state or a choice",
                    leaf.name
                )
            }
        };
        let Some(rules) = &receiver.completion else {
            return CompletionEvent::Stable;
        };
        let call = self.call_at(CallKind::Completion, receiver_index);

        if let Err(error) = self.record(call) {
            return CompletionEvent::Failed(error);
        }

        match self.answer(rules, receiver_index) {
            Answer::Transition(target) => CompletionEvent::Transition {
                source: receiver.name,
                target,
            },
            // The validation of the description lets a completion function
            // answer only `Unhandled` and `Transition`.
            _ => CompletionEvent::Stable,
        }
    }

    /// Handles the failure of a behavior during a transition.
    ///
    /// With a recovery function, the machine drops the whole configuration,
    /// calls the function and runs a segment from the top region to its target. A
    /// failure in that segment, or a machine without the function, poisons the
    /// machine. A poisoned root keeps no record.
    ///
    /// A child that its parent enters or exits does not recover. The failure is
    /// a failure of the transition of the parent, which the parent handles.
    pub(super) fn fail(&mut self, error: Call) -> Finish {
        let recovery = match (self.recovering, self.role) {
            (false, Role::Root | Role::Selecting) => self.description.recovery,
            (true, _) | (false, Role::Driven) => None,
        };
        let Some(target) = recovery else {
            self.release();
            self.poisoned = true;

            return Finish::Execution {
                error,
                recovered: false,
            };
        };

        self.abandon();
        self.trace.push(Call::recovery());
        self.recovering = true;

        let reached = self.segment(0, &target);

        self.settle_recovery(error, reached)
    }

    /// Processes the completion events after a recovery, and returns the
    /// failure of `error` with the result of the recovery.
    ///
    /// A child can leave through an exit point after a recovery. The result
    /// then carries the failure to its parent, which continues. A failure that
    /// occurred later replaces `error`.
    pub(super) fn settle_recovery(
        &mut self,
        error: Call,
        reached: Result<Reached, Call>,
    ) -> Finish {
        match self.settle(reached) {
            // A child that recovers into a final state of its top region stays
            // active in it, and its submachine state completes.
            Finish::Stable | Finish::Completed => Finish::Execution {
                error,
                recovered: true,
            },
            // The machine is not active, so the failure does not report a
            // recovery.
            Finish::Ended => Finish::Execution {
                error,
                recovered: false,
            },
            Finish::Left(exit_point, None) => Finish::Left(exit_point, Some(error)),
            other => other,
        }
    }
}
