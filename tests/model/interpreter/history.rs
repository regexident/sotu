//! History: what an exit records and what a history target restores.
//!
//! A record is the list of the active states, from the outermost down to the
//! leaf, at the time that the step began. The restoration reads the part
//! of the list below the composite state and turns it into a target. This
//! target is an ordinary one, so the segment that runs it needs no other rule
//! for the recorded states.

use super::super::description::{Data, Destination, Name, Target};
use super::super::observation::{Active, Call};
use super::super::vertex::{HistoryKind, VertexKind};
use super::run::{Reached, Run};

impl Run<'_> {
    /// Records the active states, from the outermost down to the leaf, in each
    /// composite state with history that the step records. The records are made
    /// before any behavior of the step runs, so they hold the data of the leaf
    /// as it was when the step began.
    ///
    /// `depth` is the number of active states that stay active during the first
    /// segment, and `target` is the target of this segment. The step records:
    ///
    /// - the composite states that the first segment exits, which are the
    ///   active composite states from `depth` on
    /// - every active composite state, if the entry that follows the target can
    ///   end at an exit point, because an exit point or a choice then leaves
    ///   composite states when the leaf has exited and can no longer be
    ///   recorded
    /// - the composite state of a history target, if it is the last composite
    ///   state that stays active, because the restoration that follows in the
    ///   same step reads the record
    ///
    /// A transition to terminate exits no composite state of this machine and
    /// records nothing.
    pub(super) fn record_step(&mut self, depth: usize, target: &Target) {
        if target.destination == Destination::Terminate {
            return;
        }

        let departed = self.active.clone();
        let Some(composites) = departed.len().checked_sub(1).map(|leaf| &departed[..leaf]) else {
            return;
        };
        let from = match self.can_end_at_exit_point(target, &departed) {
            true => 0,
            false => depth,
        };

        for composite in composites.iter().skip(from) {
            if self.description.vertex(composite.name).history.is_some() {
                self.history.insert(composite.name, departed.clone());
            }
        }

        let Destination::History(name) = target.destination else {
            return;
        };
        let stays_active = depth > 0 && departed[depth - 1].name == name;

        if stays_active && self.description.vertex(name).history.is_some() {
            self.history.insert(name, departed);
        }
    }

    /// Records the active states in each composite state with history that
    /// contains the leaf. The parent of a submachine state does this for the
    /// child when it exits the child, because the exit leaves every state of
    /// the child and no choice follows it.
    pub(super) fn record_all(&mut self) {
        let departed = self.active.clone();
        let Some(composites) = departed.len().checked_sub(1).map(|leaf| &departed[..leaf]) else {
            return;
        };

        for composite in composites {
            if self.description.vertex(composite.name).history.is_some() {
                self.history.insert(composite.name, departed.clone());
            }
        }
    }

    /// Returns `true` if the machine keeps the leaf that a transition to
    /// `target` exits until the transition ends.
    ///
    /// It does so if the entry that follows the target can end at an exit
    /// point. A machine without exit points and without choices keeps no leaf,
    /// also for a history target whose record the description does not tell.
    pub(super) fn keeps_leaf(&self, target: &Target) -> bool {
        let has_choice = self
            .description
            .vertices
            .iter()
            .any(|vertex| vertex.kind == VertexKind::Choice);
        let has_exit_point = self.description.exit_points().next().is_some();

        (has_choice || has_exit_point) && self.can_end_at_exit_point(target, &self.active)
    }

    /// Returns `true` if the entry that follows `target` can end at an exit
    /// point: it ends at one, or it reaches a choice, which can pick one.
    ///
    /// The entry of a composite state runs its initial transition. The entry
    /// of a history target runs the target of the restoration. If the active
    /// states `departed` hold the composite state of the history target, this
    /// target is the one that its record makes, and the record is the list
    /// `departed`. Another composite state can hold the record of an earlier
    /// step, and the description does not tell which, so the entry counts as
    /// one that reaches a choice.
    ///
    /// The validation of the description makes each initial target and each
    /// default history target lie properly inside its composite state. Each
    /// step of the walk goes deeper, so the walk ends.
    fn can_end_at_exit_point(&self, target: &Target, departed: &[Active]) -> bool {
        let mut target = *target;

        loop {
            let name = match target.destination {
                Destination::Exit(_) => return true,
                Destination::Terminate => return false,
                Destination::Vertex(name) => name,
                Destination::History(name) => {
                    if !departed.iter().any(|active| active.name == name) {
                        return true;
                    }

                    target = self.recorded_target(name, departed);

                    continue;
                }
            };
            let vertex = self.description.vertex(name);

            match vertex.kind {
                VertexKind::Choice => return true,
                // The child of a submachine state has its own choices and its
                // own history, and no choice of it runs in a segment of this
                // machine.
                VertexKind::Simple | VertexKind::Final | VertexKind::Submachine => {
                    return false;
                }
                VertexKind::Composite => {
                    let Some(initial) = vertex.initial else {
                        panic!("the composite state `{name}` has no initial transition");
                    };

                    target = initial;
                }
            }
        }
    }

    /// Restores the history of the composite state `composite`, which is
    /// active, as a new segment inside it.
    ///
    /// The restoration removes the record. But if the target is a composite
    /// state that the record holds, the segment enters it by default, and the
    /// record stays, because the composite state can be left before a new leaf
    /// is active. A second restoration after a removal finds no record and takes
    /// the default target of the composite state, unless a step records it in
    /// the meantime. A step records it if the step exits it, if the entry that
    /// follows the target of the step can end at an exit point while it is
    /// active, or if the step goes to a history target that has it as its
    /// boundary.
    pub(super) fn restore(&mut self, composite: Name) -> Result<Reached, Call> {
        let target = match self.history.remove(composite) {
            Some(record) => {
                let target = self.recorded_target(composite, &record);

                if let Destination::Vertex(name) = target.destination
                    && self.description.vertex(name).kind == VertexKind::Composite
                    && record.iter().any(|active| active.name == name)
                {
                    self.history.insert(composite, record);
                }

                target
            }
            None => self.default_target(composite),
        };

        self.segment(self.active.len(), &target)
    }

    /// Returns the target that a composite state without a usable record
    /// enters: its default history target, or its initial transition if it has
    /// none.
    fn default_target(&self, composite: Name) -> Target {
        let vertex = self.description.vertex(composite);
        let default = vertex.history.and_then(|history| history.default);

        match (default, vertex.initial) {
            (Some(target), _) | (None, Some(target)) => target,
            (None, None) => panic!("the composite state `{composite}` has no initial transition"),
        }
    }

    /// Returns the target that restores `record` in the composite state
    /// `composite`.
    ///
    /// A leaf that is a final state directly in `composite` is never restored.
    /// For shallow history the target is the direct substate that holds the
    /// leaf. If it is a composite state, the segment enters it by default. For
    /// deep history the target is the leaf, and the segment enters the
    /// composite states on the way to it without their initial transitions. A
    /// leaf that is a final state in a deeper composite state is not restored
    /// either. The target is that composite state, which the segment enters by
    /// default.
    fn recorded_target(&self, composite: Name, record: &[Active]) -> Target {
        let description = self.description;
        let position = record
            .iter()
            .position(|active| active.name == composite)
            .unwrap_or_else(|| panic!("the record of `{composite}` does not hold it"));
        let below = &record[position + 1..];
        let (Some(leaf), Some(direct)) = (below.last(), below.first()) else {
            panic!("the record of `{composite}` has no state below it");
        };
        let leaf_vertex = description.vertex(leaf.name);
        let is_direct = below.len() == 1;

        if leaf_vertex.kind == VertexKind::Final && is_direct {
            return self.default_target(composite);
        }

        let Some(kind) = description
            .vertex(composite)
            .history
            .map(|history| history.kind)
        else {
            panic!("the composite state `{composite}` has no history");
        };

        match (kind, leaf_vertex.kind) {
            (HistoryKind::Shallow, _) if !is_direct => Target::vertex(direct.name),
            (HistoryKind::Deep, VertexKind::Submachine) => Target::vertex(leaf.name).restored(),
            (HistoryKind::Deep, VertexKind::Final) => {
                let Some(inner) = leaf_vertex.parent else {
                    panic!("the final state `{}` has no composite state", leaf.name);
                };

                Target::vertex(inner)
            }
            _ => match leaf.data {
                Some(value) => Target::vertex(leaf.name).with_data(Data::Fixed(value)),
                None => Target::vertex(leaf.name),
            },
        }
    }
}
