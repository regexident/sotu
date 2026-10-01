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
                self.release_held();
                self.run_effect(target)?;

                Ok(self.end(Termination::Terminated))
            }
            Destination::Exit(exit_point) => {
                self.exit_down_to(0, false)?;
                self.release_held();
                self.run_effect(target)?;

                Ok(self.end(Termination::Exited(exit_point)))
            }
            Destination::Vertex(name) => {
                let is_choice = self.description.vertex(name).kind == VertexKind::Choice;
                let holds = is_choice && self.retains_leaf(depth);

                self.exit_down_to(depth, holds)?;

                // The leaf stays alive for each further choice of the chain.
                if !is_choice {
                    self.release_held();
                }

                self.run_effect(target)?;

                self.enter(name, depth, target.data, false)
            }
            Destination::History(name) => {
                self.exit_down_to(depth, false)?;
                self.release_held();
                self.run_effect(target)?;

                self.enter(name, depth, None, true)
            }
        }
    }

    /// Drops the data of the leaf that a choice kept alive, if there is one.
    pub(super) fn release_held(&mut self) {
        let Some(held) = self.held.take() else {
            return;
        };

        if let Some(value) = held.data {
            self.trace.push(Call::dropped(held.name, value));
        }
    }

    /// Exits the active states below `depth`, innermost first. A state that
    /// fails to exit stays in the configuration.
    ///
    /// The first state that a transition exits is its leaf. When the exit
    /// behavior of the leaf has returned, the transition records the active
    /// states in each composite state with history that this segment exits, and
    /// then the composite states exit. A later segment of the same transition
    /// records in each composite state that it exits just before its exit
    /// behavior, if the composite state was active when the transition began.
    ///
    /// If `holds` is set, the first exit of a transition keeps the data of its
    /// leaf alive in `held` and does not drop it.
    fn exit_down_to(&mut self, depth: usize, holds: bool) -> Result<(), Call> {
        let description = self.description;

        while self.active.len() > depth {
            let index = self.active.len() - 1;
            let vertex = description.vertex(self.active[index].name);
            let leaf_departs = self.departed.is_none();

            if !leaf_departs {
                self.record_departed(vertex.name);
            }

            if vertex.exit {
                let call = self.call_at(CallKind::Exit, index);

                self.record(call)?;
            }

            if leaf_departs {
                self.depart(depth);
            }

            match leaf_departs && holds {
                true => self.held = self.active.pop(),
                false => self.drop_leaf(),
            }
        }

        Ok(())
    }

    /// Enters the states of the path to `name` below `depth`, outermost first.
    /// A state is active before its entry behavior runs. A composite state
    /// that is the target runs its initial transition as a new segment. A choice
    /// that is the target is no state: its containing states are entered, and
    /// then its function runs.
    ///
    /// If `history` is set, `name` is the composite state of a history target.
    /// The composite state is entered like any other, and then the restoration
    /// takes the place of its initial transition.
    fn enter(
        &mut self,
        name: Name,
        depth: usize,
        data: Option<Data>,
        history: bool,
    ) -> Result<Reached, Call> {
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
        let Some(active) = self.active.pop() else {
            return;
        };

        if let Some(value) = active.data {
            self.trace.push(Call::dropped(active.name, value));
        }
    }

    /// Drops the whole configuration, innermost first, without exit behaviors.
    pub(super) fn abandon(&mut self) {
        self.release_held();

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
