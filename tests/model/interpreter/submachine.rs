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

use super::super::description::Event;
use super::super::description::Name;
use super::super::observation::{Call, Configuration, Failure, Response, Termination};
use super::super::vertex::VertexKind;
use super::run::{Finish, Reached, Role, Run};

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
    pub(super) fn offer_to_child(&mut self, event: Event) -> Option<Result<Response, Failure>> {
        let description = self.description;
        let leaf = self.active.last()?;
        let vertex = description.vertex(leaf.name);
        let child = vertex.child.as_ref()?;

        if !child.kinds.contains(&event.kind) {
            return None;
        }

        let mut run = self.child_run(vertex.name, Role::Selecting);
        let result = run.dispatch(event);
        let run = self.take_child(vertex.name, run);

        match result {
            Ok(Response::Discarded) => None,
            Ok(Response::Transitioned) if run.completed => {
                let finish = self.settle(Ok(Reached::Settled));

                Some(Self::result_of(finish))
            }
            Ok(Response::Terminated) => {
                self.end(Termination::Terminated);

                Some(Ok(Response::Terminated))
            }
            Ok(response) => Some(Ok(response)),
            Err(Failure::Execution {
                error,
                recovered: true,
            }) => {
                // The child recovered. If it recovered into a final state of its
                // top region, the submachine state completes. A failure of that
                // completion poisons the machine, because the recovery of the
                // child is the recovery of this failure.
                self.recovering = true;

                let finish = self.settle_recovery(error, Ok(Reached::Settled));

                Some(Self::result_of(finish))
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

                Some(Self::result_of(finish))
            }
            Err(failure) => Some(Err(failure)),
        }
    }

    /// Enters the child of the submachine state `name`: its initial transition
    /// or, if `entry_point` names one, the transition of that entry point, and
    /// the completion events that follow it.
    ///
    /// A failure of the child is a failure of the transition of the parent, and
    /// the child does not recover. The child drops what it entered.
    pub(super) fn enter_child(
        &mut self,
        name: Name,
        entry_point: Option<Name>,
    ) -> Result<Reached, Call> {
        let mut child = self.child_run(name, Role::Driven);
        let finish = match entry_point {
            None => child.start(),
            Some(entry_point) => child.start_through(entry_point),
        };

        self.take_child(name, child);

        match finish {
            Finish::Stable | Finish::Completed => Ok(Reached::Settled),
            Finish::Ended => Ok(self.end(Termination::Terminated)),
            Finish::Completion(error) => Ok(Reached::CompletionFailed(error)),
            Finish::Execution { error, .. } => Err(error),
        }
    }

    /// Exits the child of the submachine state `name`: the history of the child
    /// records its leaf, and then every state of the child exits, innermost
    /// first.
    ///
    /// A failing exit behavior is a failure of the transition of the parent.
    /// The child drops its remaining states at once, because the parent does not
    /// hold the child when it recovers.
    pub(super) fn exit_child(&mut self, name: Name) -> Result<(), Call> {
        let mut child = self.child_run(name, Role::Driven);

        child.record_all();

        let result = child.exit_down_to(0);

        if result.is_err() {
            child.abandon();
        }

        self.take_child(name, child);

        result
    }

    /// Drops the data of the states of `configuration` without exit behaviors:
    /// the child first, and each configuration from the leaf outward.
    pub(super) fn drop_configuration(&mut self, configuration: Configuration) {
        if let Some(inside) = configuration.inside {
            self.drop_configuration(*inside);
        }

        for active in configuration.active.iter().rev() {
            if let Some(value) = active.data {
                self.trace.push(Call::dropped(active.name, value));
            }
        }
    }
}
