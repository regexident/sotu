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
    /// - every active composite state, if the target is a choice, because the
    ///   function of the choice runs when the leaf has exited and the later
    ///   segments cannot record it
    /// - the composite state of a history target, if it is the last composite
    ///   state that stays active, because the restoration that follows in the
    ///   same step reads the record
    ///
    /// A transition to terminate exits no state and records nothing. A choice
    /// that the step reaches only after it entered a composite state makes no
    /// further record.
    pub(super) fn record_step(&mut self, depth: usize, target: &Target) {
        let from = match target.destination {
            Destination::Terminate => return,
            Destination::Vertex(name)
                if self.description.vertex(name).kind == VertexKind::Choice =>
            {
                0
            }
            _ => depth,
        };
        let departed = self.active.clone();
        let Some(composites) = departed.len().checked_sub(1).map(|leaf| &departed[..leaf]) else {
            return;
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

    /// Restores the history of the composite state `composite`, which is
    /// active, as a new segment inside it.
    ///
    /// The restoration removes the record. A second restoration finds no
    /// record and takes the default target of the composite state, unless a
    /// step records it in the meantime. A step records it if the step exits it,
    /// if the step goes to a choice while it is active, or if the step goes to
    /// a history target that has it as its boundary.
    pub(super) fn restore(&mut self, composite: Name) -> Result<Reached, Call> {
        let target = match self.history.remove(composite) {
            Some(record) => self.recorded_target(composite, &record),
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
