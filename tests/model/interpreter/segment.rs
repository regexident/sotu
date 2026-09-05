//! The execution of one transition segment: exits, effect and entries.

use super::super::description::{Data, Destination, Name, Target};
use super::super::observation::{Active, Call, CallKind, Termination};
use super::super::vertex::VertexKind;
use super::run::{Reached, Run};

impl Run<'_> {
    /// Returns the number of active states that stay active during a
    /// transition from `source` to `target`.
    ///
    /// For an external transition these are the composite states that properly
    /// contain both the source and the target. For a local transition they are
    /// the source and its containing states, and the validation of the
    /// description makes sure that the source is a composite state that
    /// properly contains the target.
    pub(super) fn boundary_depth(&self, source: Name, local: bool, target: &Target) -> usize {
        let Destination::Vertex(name) = target.destination else {
            // An exit point leaves the whole machine, and terminate leaves
            // every state active.
            return 0;
        };
        let source_path = self.description.path(source);

        if local {
            return source_path.len();
        }

        let target_path = self.description.path(name);
        let source_containers = &source_path[..source_path.len() - 1];
        let target_containers = &target_path[..target_path.len() - 1];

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
            Destination::Exit(exit_point) => {
                self.exit_down_to(0)?;
                self.run_effect(target)?;

                Ok(self.end(Termination::Exited(exit_point)))
            }
            Destination::Vertex(name) => {
                self.exit_down_to(depth)?;
                self.run_effect(target)?;

                self.enter(name, depth, target.data)
            }
        }
    }

    /// Exits the active states below `depth`, innermost first. A state that
    /// fails to exit stays in the configuration.
    fn exit_down_to(&mut self, depth: usize) -> Result<(), Call> {
        let description = self.description;

        while self.active.len() > depth {
            let index = self.active.len() - 1;
            let vertex = description.vertex(self.active[index].name);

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
    /// that is the target runs its initial transition as a new segment. A choice
    /// that is the target is no state: its containing states are entered, and
    /// then its function runs.
    fn enter(&mut self, name: Name, depth: usize, data: Option<Data>) -> Result<Reached, Call> {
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

            if is_target && vertex.kind == VertexKind::Composite {
                let Some(initial) = vertex.initial else {
                    panic!(
                        "the composite state `{}` has no initial transition",
                        vertex.name
                    );
                };

                return self.segment(self.active.len(), &initial);
            }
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
        let Some(active) = self.active.pop() else {
            return;
        };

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
