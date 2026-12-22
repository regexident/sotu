//! The execution of one transition segment: exits, effect and entries.

use super::super::description::{Data, Destination, Name, Target};
use super::super::observation::{Active, Call, CallKind, Termination};
use super::super::vertex::VertexKind;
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
            // child runs for an event, also for a completion transition.
            Destination::Exit(exit_point) => match self.role {
                Role::Root => {
                    self.exit_down_to(0)?;
                    self.run_effect(target)?;

                    Ok(self.end(Termination::Exited(exit_point)))
                }
                Role::Selecting if !self.recovering => {
                    self.exit_down_to(0)?;
                    self.run_effect(target)?;

                    Ok(Reached::Left(exit_point))
                }
                Role::Selecting | Role::Driven => panic!(
                    "the model does not define a transition to the exit point `{exit_point}` \
                     in the entry of a child or in a recovery, because the parent has no \
                     continuation to apply there: the validation of the description rejects \
                     each description in which the entry of a child or a recovery can \
                     reach an exit point"
                ),
            },
            Destination::Vertex(name) => {
                self.exit_down_to(depth)?;
                self.run_effect(target)?;

                self.enter(name, depth, target, false)
            }
            Destination::History(name) => {
                self.exit_down_to(depth)?;
                self.run_effect(target)?;

                self.enter(name, depth, target, true)
            }
        }
    }

    /// Exits the active states below `depth`, innermost first. A state that
    /// fails to exit stays in the configuration. When the exit behavior of a
    /// state has returned, the state leaves the configuration and the model
    /// drops its data. A submachine state exits its child first.
    pub(super) fn exit_down_to(&mut self, depth: usize) -> Result<(), Call> {
        let description = self.description;

        while self.active.len() > depth {
            let index = self.active.len() - 1;
            let vertex = description.vertex(self.active[index].name);

            if vertex.kind == VertexKind::Submachine {
                self.exit_child(vertex.name)?;
            }

            if vertex.exit {
                let call = self.call_at(CallKind::Exit, index);

                self.record(call)?;
            }

            self.drop_leaf();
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

            self.active.push(Active {
                name: vertex.name,
                data: value,
            });

            if vertex.entry {
                let call = self.call_at(CallKind::Entry, self.active.len() - 1);

                self.record(call)?;
            }

            if vertex.kind == VertexKind::Submachine {
                return self.enter_child(vertex.name, target.entry_point);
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
    /// data. The child of a submachine state that is still active drops first.
    fn drop_leaf(&mut self) {
        let Some(active) = self.active.pop() else {
            return;
        };

        if let Some(inside) = self.inside.take() {
            self.drop_configuration(*inside);
        }

        if let Some(value) = active.data {
            self.trace.push(Call::dropped(active.name, value));
        }
    }

    /// Drops the whole configuration, innermost first, without exit behaviors.
    pub(super) fn abandon(&mut self) {
        while !self.active.is_empty() {
            self.drop_leaf();
        }
    }

    /// Ends the machine. The configuration goes away.
    pub(super) fn end(&mut self, termination: Termination) -> Reached {
        self.abandon();
        self.ended = Some(termination);

        Reached::Ended
    }
}
