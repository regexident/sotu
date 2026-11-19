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

use super::super::description::Name;
use super::super::observation::{Call, Configuration, Termination};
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

    /// Enters the child of the submachine state `name` by default: its initial
    /// transition and the completion events that follow it.
    ///
    /// A failure of the child is a failure of the transition of the parent, and
    /// the child does not recover. The child drops what it entered.
    pub(super) fn enter_child(&mut self, name: Name) -> Result<Reached, Call> {
        let mut child = self.child_run(name, Role::Driven);
        let finish = child.start();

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
