//! The execution of one transition segment: exits, effect and entries.

use super::super::description::{Data, Destination, Name, Target};
use super::super::observation::{Active, Call, CallKind, Termination};
use super::super::vertex::{Description, VertexKind};
use super::run::{Reached, Role, Run};

impl Run<'_> {
    /// Returns the number of active states that stay active during a
    /// transition from `source` to `target`.
    ///
    /// For an external transition these are the composite states that properly
    /// contain both the source and the target. For a local transition they are
    /// the source and its containing states, and the validation of the
    /// description makes sure that the source is a composite state that
    /// properly contains the target.
    ///
    /// The history of a composite state lies in the region of that composite
    /// state, so the composite state contains it. A transition from the
    /// composite state itself to its history is external, and it leaves and
    /// enters the composite state. A transition from a state below it keeps it
    /// active.
    pub(super) fn boundary_depth(&self, source: Name, local: bool, target: &Target) -> usize {
        let (name, contains_itself) = match target.destination {
            Destination::Vertex(name) => (name, false),
            Destination::History(name) => (name, true),
            // An exit point leaves the whole machine, and terminate leaves
            // every state active.
            Destination::Exit(_) | Destination::Terminate => return 0,
        };
        let source_path = self.description.path(source);

        if local {
            return source_path.len();
        }

        let target_path = self.description.path(name);
        let source_containers = &source_path[..source_path.len() - 1];
        let target_containers = match contains_itself {
            true => &target_path[..],
            false => &target_path[..target_path.len() - 1],
        };

        source_containers
            .iter()
            .zip(target_containers)
            .take_while(|(from_source, from_target)| from_source == from_target)
            .count()
    }

    /// Runs the exits, the effect and the entries of one segment.
    ///
    /// An error is the call of the behavior that failed.
    pub(super) fn segment(&mut self, depth: usize, target: &Target) -> Result<Reached, Call> {
        match target.destination {
            Destination::Terminate => {
                self.run_effect(target)?;

                Ok(self.end(Termination::Terminated))
            }
            // A transition to an exit point runs to its end in each machine: the
            // machine exits every state and runs the effect. A root machine
            // ends. The child of a submachine state reports the exit point, and
            // its parent runs the rest. This holds for each transition that the
            // child runs, also for a completion transition and for the
            // transition that enters it.
            Destination::Exit(exit_point) => match self.role {
                Role::Root => {
                    self.leave_down_to(0, target)?;
                    self.run_effect(target)?;

                    Ok(self.end(Termination::Exited(exit_point)))
                }
                Role::Selecting | Role::Driven => {
                    self.leave_down_to(0, target)?;
                    self.run_effect(target)?;

                    Ok(Reached::Left(exit_point))
                }
            },
            Destination::Vertex(name) => {
                self.leave_down_to(depth, target)?;
                self.run_effect(target)?;

                self.enter(name, depth, target, false)
            }
            Destination::History(name) => {
                self.leave_down_to(depth, target)?;
                self.run_effect(target)?;

                self.enter(name, depth, target, true)
            }
        }
    }

    /// Exits the active states below `depth` for a segment to `target`. If the
    /// segment exits the leaf, the history records it after its exit behavior.
    /// If the machine keeps the leaf, the leaf moves to `held` and its data
    /// stays alive.
    fn leave_down_to(&mut self, depth: usize, target: &Target) -> Result<(), Call> {
        let exits_leaf = self.active.len() > depth
            && self.active.last().is_some_and(|leaf| {
                self.description.vertex(leaf.name).kind != VertexKind::Composite
            });

        if exits_leaf {
            let keeps = self.keeps_leaf(target);

            self.exit_leaf(self.description)?;
            self.record_step(depth, target);

            if keeps {
                self.held = self.active.pop();
            } else {
                self.drop_leaf();
            }
        }

        self.exit_down_to(depth)
    }

    /// Drops the data of the leaf that the transition keeps, if it keeps one.
    pub(super) fn drop_held(&mut self) {
        let held = self.held.take();

        self.drop_data(held);
    }

    /// Exits the active states below `depth`, innermost first. A state that
    /// fails to exit stays in the configuration. When the exit behavior of a
    /// state has returned, the state leaves the configuration and the model
    /// drops its data. A submachine state exits its child first.
    pub(super) fn exit_down_to(&mut self, depth: usize) -> Result<(), Call> {
        let description = self.description;

        while self.active.len() > depth {
            self.exit_leaf(description)?;
            self.drop_leaf();
        }

        Ok(())
    }

    /// Exits every active state and returns the leaf, which the parent of this
    /// machine keeps as a record. The data of the leaf stays alive while the
    /// composite states exit. If one of them fails to exit, the data drops.
    pub(super) fn exit_into_record(&mut self) -> Result<Option<Active>, Call> {
        if self.active.is_empty() {
            return Ok(None);
        }

        self.exit_leaf(self.description)?;
        self.record_all();

        let leaf = self.active.pop();

        if let Err(error) = self.exit_down_to(0) {
            self.drop_data(leaf);

            return Err(error);
        }

        Ok(leaf)
    }

    /// Runs the exit behaviors of the leaf, which stays in the configuration.
    /// A submachine state exits its child first.
    fn exit_leaf(&mut self, description: &Description) -> Result<(), Call> {
        let index = self.active.len() - 1;
        let vertex = description.vertex(self.active[index].name);

        if vertex.kind == VertexKind::Submachine {
            self.exit_child(vertex.name)?;
        }

        if vertex.exit {
            let call = self.call_at(CallKind::Exit, index);

            if let Err(error) = self.record(call) {
                // The child of a submachine state exited before and has its
                // record, so the state leaves without a discard of the child.
                if vertex.kind == VertexKind::Submachine {
                    self.drop_leaf();
                }

                return Err(error);
            }
        }

        Ok(())
    }

    /// Enters the states of the path to `name` below `depth`, outermost first.
    /// A state is active before its entry behavior runs. A composite state
    /// that is the target runs its initial transition as a new segment. A
    /// submachine state that is the target enters its child after its own entry
    /// behavior, by default or through the entry point of `target`. A choice
    /// that is the target is no state: its containing states are entered, and
    /// then its function runs.
    ///
    /// The data of the target `target` goes to the state that it names. If
    /// `history` is set, `name` is the composite state of a history target. The
    /// composite state is entered like any other, and then the restoration
    /// takes the place of its initial transition.
    fn enter(
        &mut self,
        name: Name,
        depth: usize,
        target: &Target,
        history: bool,
    ) -> Result<Reached, Call> {
        let data = target.data;
        let description = self.description;
        let path = description.path(name);
        let kept: Vec<Name> = self.active.iter().map(|active| active.name).collect();
        let is_choice = description.vertex(name).kind == VertexKind::Choice;
        let states = match is_choice {
            true => path.len() - 1,
            false => path.len(),
        };

        assert_eq!(
            kept,
            path[..depth],
            "the model enters `{name}` from states that do not contain it"
        );

        for (position, state) in path.iter().copied().enumerate().take(states).skip(depth) {
            let vertex = description.vertex(state);
            let is_target = position + 1 == path.len();
            let value = match data {
                Some(Data::Fixed(value)) if is_target => Some(value),
                Some(Data::Payload) if is_target => Some(self.event.bits),
                _ => None,
            };

            // The next leaf drops the kept one before its entry behavior.
            if vertex.kind != VertexKind::Composite {
                self.drop_held();
            }

            self.active.push(Active {
                name: vertex.name,
                data: value,
            });

            if vertex.entry {
                let call = self.call_at(CallKind::Entry, self.active.len() - 1);

                if let Err(error) = self.record(call) {
                    // A submachine state that fails to enter drops the record
                    // of its child at once.
                    if vertex.kind == VertexKind::Submachine {
                        self.discard_child(vertex.name);
                    }

                    return Err(error);
                }
            }

            if vertex.kind == VertexKind::Submachine {
                return self.enter_child(vertex.name, target.entry_point, target.restored);
            }

            if is_target && vertex.kind == VertexKind::Composite && !history {
                let Some(initial) = vertex.initial else {
                    panic!(
                        "the composite state `{}` has no initial transition",
                        vertex.name
                    );
                };

                return self.segment(self.active.len(), &initial);
            }
        }

        // A local transition or a transition from below enters nothing before
        // the restoration, because the composite state is active already.
        if history {
            return self.restore(name);
        }

        match is_choice {
            true => self.choose(name),
            false => Ok(Reached::Settled),
        }
    }

    /// Calls the function of the choice `name`, which lies in the region of an
    /// active state, and runs the segment that it returns. The choice is the
    /// source of that segment.
    fn choose(&mut self, name: Name) -> Result<Reached, Call> {
        let description = self.description;
        let vertex = description.vertex(name);

        self.record(Call::choice(name))?;

        let (event, counter) = (self.event, self.counter);
        let Some(branch) = vertex
            .branches
            .iter()
            .find(|branch| branch.applies(&event, counter))
        else {
            panic!("no branch of the choice `{name}` applies");
        };
        let depth = self.boundary_depth(name, false, &branch.target);

        self.segment(depth, &branch.target)
    }

    /// Removes the leaf from the configuration and records the drop of its
    /// data.
    fn drop_leaf(&mut self) {
        let leaf = self.active.pop();

        self.drop_data(leaf);
    }

    /// Records the drop of the data of `state`, if it has data.
    pub(super) fn drop_data(&mut self, state: Option<Active>) {
        if let Some(Active {
            name,
            data: Some(value),
        }) = state
        {
            self.trace.push(Call::dropped(name, value));
        }
    }

    /// Drops the whole configuration, innermost first, without exit behaviors.
    /// The child of a submachine state that is the leaf drops first, with its
    /// configuration or its record. A leaf that the transition keeps drops
    /// with the configuration, as its innermost part.
    pub(super) fn abandon(&mut self) {
        self.drop_held();

        while let Some(leaf) = self.active.last() {
            if self.description.vertex(leaf.name).kind == VertexKind::Submachine {
                self.discard_child(leaf.name);
            }

            self.drop_leaf();
        }
    }

    /// Drops the whole configuration without exit behaviors. A root machine
    /// then also drops its history and every record of its submachine fields,
    /// because its run is over. A child has no run of its own, so its history
    /// stays.
    pub(super) fn release(&mut self) {
        self.abandon();

        if self.role == Role::Root {
            self.history.clear();
            self.reset_fields();
        }
    }

    /// Ends the machine. The configuration and the records go away.
    pub(super) fn end(&mut self, termination: Termination) -> Reached {
        // The record of the child of a kept submachine state drops first, as
        // the child of an active one does.
        if let Some(held) = &self.held
            && self.description.vertex(held.name).kind == VertexKind::Submachine
        {
            self.discard_child(held.name);
        }

        self.release();
        self.ended = Some(termination);

        Reached::Ended
    }
}
