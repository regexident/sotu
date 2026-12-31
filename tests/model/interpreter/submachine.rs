//! Submachine states: the child that a state runs, and the operations that the
//! parent applies to it.
//!
//! A submachine state is a leaf of its parent. Its child is a machine in its
//! own right, so the model runs the child with a [`Run`] of its own, over the
//! description, the configuration and the store of the child. The parent keeps
//! the configuration of the child in `inside`, and the store of the child in
//! `children`. The two runs share the trace, because the calls of both machines
//! form one trace.

use std::mem;

use super::super::description::{Data, Destination, Event, Name, Target};
use super::super::observation::{Active, Call, Configuration, Failure, Response, Termination};
use super::super::vertex::VertexKind;
use super::run::{Answered, Finish, Reached, Role, Run};

impl<'model> Run<'model> {
    /// Returns the run of the child of the submachine state `name`, with the
    /// role `role`.
    ///
    /// The run starts with the configuration and the store that the child had
    /// after its last operation, and it takes over the trace until
    /// [`Run::take_child`].
    fn child_run(&mut self, name: Name, role: Role) -> Run<'model> {
        let description = self.description;
        let Some(child) = &description.vertex(name).child else {
            panic!("the vertex `{name}` is not a submachine state");
        };
        let configuration = self.inside.take().map(|inside| *inside).unwrap_or_default();
        let store = self.children.remove(name).unwrap_or_default();
        let mut run = Run::new(
            &child.description,
            self.armed,
            self.event,
            configuration,
            store,
        );

        run.role = role;
        run.trace = mem::take(&mut self.trace);

        run
    }

    /// Takes the trace, the configuration and the store from the run of the
    /// child of the submachine state `name`. The run says in `ended` and
    /// `completed` how its operation ended.
    fn take_child(&mut self, name: Name, mut run: Run<'model>) -> Run<'model> {
        self.trace = mem::take(&mut run.trace);
        self.children.insert(name, run.take_store());

        // A child without a state has no configuration. The parent keeps its
        // submachine state until the operation that follows removes it.
        self.inside = match run.active.is_empty() {
            true => None,
            false => Some(Box::new(Configuration {
                active: mem::take(&mut run.active),
                inside: run.inside.take(),
            })),
        };

        run
    }

    /// Returns `true` if the child of the submachine state `name` is in a final
    /// state of its top region.
    pub(super) fn child_is_complete(&self, name: Name) -> bool {
        let Some(inside) = &self.inside else {
            return false;
        };
        let Some(leaf) = inside.active.last() else {
            return false;
        };
        let Some(child) = &self.description.vertex(name).child else {
            panic!("the vertex `{name}` is not a submachine state");
        };
        let vertex = child.description.vertex(leaf.name);

        vertex.kind == VertexKind::Final && vertex.parent.is_none()
    }

    /// Offers `event` to the child of the active submachine state, if the leaf
    /// is one and the event map projects the kind of the event into the child.
    ///
    /// Returns `None` if the child leaves the event unhandled, and then the
    /// handlers of the parent receive it. Otherwise it returns the result of
    /// the event.
    ///
    /// A failure of the child in a transition that it selected leads to the
    /// recovery of the child, if it has one. Then the submachine state stays
    /// active, or the machine ends if the recovery ends it. Without a recovery,
    /// or after a failure of the recovery, the child has dropped its states and
    /// the failure is a failure of the transition of the parent.
    ///
    /// If the child leaves through an exit point, the child ran its transition
    /// to the end and has no state. The continuation of the submachine state
    /// maps the exit point to a target, and this machine runs the target as the
    /// transition of the submachine state. If the target is an exit point of
    /// this machine, this machine is itself a child, and it reports the exit
    /// point to its own parent after it ran its part.
    ///
    /// A child that recovers can leave through an exit point too. This machine
    /// continues in the same way and reports the failure of the child, or a
    /// later failure of its own.
    pub(super) fn offer_to_child(&mut self, event: Event) -> Option<Answered> {
        let description = self.description;
        let leaf = self.active.last()?;
        let vertex = description.vertex(leaf.name);
        let child = vertex.child.as_ref()?;

        if !child.kinds.contains(&event.kind) {
            return None;
        }

        let mut run = self.child_run(vertex.name, Role::Selecting);
        let answered = run.answer_event(event);
        let run = self.take_child(vertex.name, run);
        let result = match answered {
            Answered::Done(result) => result,
            Answered::Left(exit_point, failure) => {
                self.keep_record(vertex.name, run.held);

                return Some(self.leave_through(vertex.name, exit_point, failure));
            }
        };

        let result = match result {
            Ok(Response::Discarded) => return None,
            Ok(Response::Transitioned) if run.completed => {
                let finish = self.settle(Ok(Reached::Settled));

                return Some(Self::answered(finish));
            }
            Ok(Response::Terminated) => {
                self.end(Termination::Terminated);

                Ok(Response::Terminated)
            }
            Ok(response) => Ok(response),
            Err(Failure::Execution {
                error,
                recovered: true,
            }) => {
                // The child recovered. If it recovered into a final state of its
                // top region, the submachine state completes. A failure of that
                // completion is a failure of a transition of this machine, which
                // has not recovered yet.
                let finish = self.settle_recovery(error, Ok(Reached::Settled));

                return Some(Self::answered(finish));
            }
            Err(Failure::Execution {
                error,
                recovered: false,
            }) => {
                let finish = match run.ended {
                    Some(_) => {
                        self.end(Termination::Terminated);

                        Finish::Execution {
                            error,
                            recovered: false,
                        }
                    }
                    None => self.fail(error),
                };

                return Some(Self::answered(finish));
            }
            Err(failure) => Err(failure),
        };

        Some(Answered::Done(result))
    }

    /// Runs the transition of the submachine state `name` that continues after
    /// the child left through the exit point `exit_point` while it handled an
    /// event, and the completion events that follow it. `failure` is the
    /// failure from which the child recovered, if it recovered.
    fn leave_through(&mut self, name: Name, exit_point: Name, failure: Option<Call>) -> Answered {
        let reached = self.continue_after(name, exit_point);
        let finish = match failure {
            Some(error) => self.settle_recovery(error, reached),
            None => self.settle(reached),
        };

        Self::answered(finish)
    }

    /// Runs the transition of the submachine state `name` that continues after
    /// the child left through the exit point `exit_point`. The child has run its
    /// part: it exited its states and ran its effect. The continuation of `name`
    /// maps the exit point to a target.
    ///
    /// The transition is external with the submachine state as source. It
    /// exits the submachine state, which has no child state to exit, and the
    /// composite states below the boundary, runs the effect of the target, and
    /// enters the target. History records the state after its exit behavior. A
    /// failure of a behavior is a failure of this transition, so this machine
    /// recovers or ends poisoned.
    ///
    /// A transition to terminate exits the submachine state and no state that
    /// contains it.
    fn continue_after(&mut self, name: Name, exit_point: Name) -> Result<Reached, Call> {
        let next = self.map_exit_point(name, exit_point);
        let terminating = next.destination == Destination::Terminate;
        let depth = self.boundary_depth(name, false, &next);

        if terminating {
            self.exit_down_to(self.active.len().saturating_sub(1))?;
        }

        self.segment(depth, &next)
    }

    /// Enters the child of the submachine state `name`: its initial transition
    /// or, if `entry_point` names one, the transition of that entry point, and
    /// the completion events that follow it. If `restored` is set, the child
    /// enters at its record, or by its initial transition if it has none. Each
    /// other entry drops the record.
    ///
    /// A failure of the child is a failure of the transition of the parent, and
    /// the child does not recover. The child drops what it entered.
    ///
    /// The child can leave through an exit point while it is entered. This
    /// machine then runs the transition of the continuation as a part of the
    /// transition that entered the child.
    pub(super) fn enter_child(
        &mut self,
        name: Name,
        entry_point: Option<Name>,
        restored: bool,
    ) -> Result<Reached, Call> {
        let record = match restored {
            true => self.records.remove(name),
            false => {
                self.discard_child(name);

                None
            }
        };
        let mut child = self.child_run(name, Role::Driven);
        let finish = match (record, entry_point) {
            (Some(record), _) => child.start_at_record(record),
            (None, None) => child.start(),
            (None, Some(entry_point)) => child.start_through(entry_point),
        };

        let child = self.take_child(name, child);

        match finish {
            Finish::Stable | Finish::Completed => Ok(Reached::Settled),
            Finish::Ended => Ok(self.end(Termination::Terminated)),
            Finish::Completion(error) => Ok(Reached::CompletionFailed(error)),
            Finish::Execution { error, .. } => Err(error),
            // A child that its parent enters does not recover, so it has no
            // failure to report.
            Finish::Left(exit_point, _) => {
                self.keep_record(name, child.held);
                self.continue_after(name, exit_point)
            }
        }
    }

    /// Keeps `leaf`, which the child of the submachine state `name` exited on
    /// its way to an exit point, as the record of that child.
    fn keep_record(&mut self, name: Name, leaf: Option<Active>) {
        if let Some(leaf) = leaf {
            self.records.insert(name, leaf);
        }
    }

    /// Enters this machine, which is a child, at `record`, as a deep history
    /// restores it.
    ///
    /// A final state is not restored: in the top region the initial transition
    /// runs, and in a composite state that composite state is entered by
    /// default. A submachine state restores its own child. A failure of a
    /// composite state on the way to the record drops the data of the record.
    fn start_at_record(&mut self, record: Active) -> Finish {
        let vertex = self.description.vertex(record.name);
        let target = match (vertex.kind, vertex.parent) {
            (VertexKind::Final, Some(composite)) => Target::vertex(composite),
            (VertexKind::Final, None) => self.description.initial,
            (VertexKind::Submachine, _) => Target::vertex(record.name).restored(),
            _ => match record.data {
                Some(value) => Target::vertex(record.name).with_data(Data::Fixed(value)),
                None => Target::vertex(record.name),
            },
        };
        let reached = self.segment(0, &target);

        if let Err(failed) = &reached
            && failed.name != record.name
        {
            self.drop_data(Some(record));
        }

        self.settle(reached)
    }

    /// Exits the child of the submachine state `name`: every state of the child
    /// exits, innermost first, the history of the child records its leaf after
    /// the exit behavior of the leaf, and the leaf becomes the record of the
    /// child.
    ///
    /// A failing exit behavior is a failure of the transition of the parent.
    /// The child drops its remaining states at once, because the parent does not
    /// hold the child when it recovers.
    pub(super) fn exit_child(&mut self, name: Name) -> Result<(), Call> {
        let mut child = self.child_run(name, Role::Driven);

        let exited = child.exit_into_record();

        if exited.is_err() {
            child.abandon();
        }

        self.take_child(name, child);

        // A child without a state left through an exit point, and it has its
        // record already.
        if let Some(leaf) = exited? {
            self.records.insert(name, leaf);
        }

        Ok(())
    }

    /// Drops the record or the configuration of the child of the submachine
    /// state `name` without exit behaviors.
    pub(super) fn discard_child(&mut self, name: Name) {
        let record = self.records.remove(name);

        self.drop_data(record);

        if self.inside.is_some() {
            let mut child = self.child_run(name, Role::Driven);

            child.abandon();
            self.take_child(name, child);
        }
    }

    /// Drops the record and the history of each child, as the reset of the
    /// submachine fields does: the fields in the order of their states, and
    /// each field before the fields of its child. The machine must have no
    /// configuration.
    pub(super) fn reset_fields(&mut self) {
        let description = self.description;

        for vertex in &description.vertices {
            if vertex.child.is_none() {
                continue;
            }

            self.discard_child(vertex.name);

            let mut child = self.child_run(vertex.name, Role::Driven);

            child.history.clear();
            child.reset_fields();
            self.take_child(vertex.name, child);
        }
    }
}
