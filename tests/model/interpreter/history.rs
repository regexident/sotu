//! History: what an exit records and what a history target restores.
//!
//! A record is the list of the active states, from the outermost down to the
//! leaf, at the time that the transition began. The restoration reads the part
//! of the list below the composite state and turns it into a target. This
//! target is an ordinary one, so the segment that runs it needs no other rule
//! for the recorded states.

use super::super::description::{Data, Name, Target};
use super::super::observation::{Active, Call};
use super::super::vertex::{HistoryKind, VertexKind};
use super::run::{Reached, Run};

impl Run<'_> {
    /// Records the active states in each composite state with history that the
    /// segment exits, which are the active composite states from `depth` on.
    ///
    /// The leaf has exited when this runs. It is still the last active state,
    /// and its data is as the exit behavior left it. The list is also what a
    /// later segment of the same transition records.
    ///
    /// A transition that entered composite states itself and then leaves them
    /// through a choice has a composite state as its first exit. No leaf of the
    /// machine exits then, so nothing records and no later segment records.
    pub(super) fn depart(&mut self, depth: usize) {
        let is_leaf = self
            .active
            .last()
            .is_some_and(|last| self.description.vertex(last.name).kind != VertexKind::Composite);

        if !is_leaf {
            self.departed = Some(Vec::new());

            return;
        }

        let departed = self.active.clone();
        let composites = &departed[depth..departed.len() - 1];

        for composite in composites {
            if self.description.vertex(composite.name).history.is_some() {
                self.history.insert(composite.name, departed.clone());
            }
        }

        self.departed = Some(departed);
    }

    /// Returns `true` if a transition to a choice must keep its exited leaf
    /// alive, when the first segment keeps the first `depth` active states.
    ///
    /// A composite state with history among them can exit later in the same
    /// transition, and then it records the leaf.
    pub(super) fn retains_leaf(&self, depth: usize) -> bool {
        self.active[..depth]
            .iter()
            .any(|active| self.description.vertex(active.name).history.is_some())
    }

    /// Records the states that were active when the transition began in the
    /// composite state `name`, which a later segment of the transition exits.
    ///
    /// A composite state that the transition entered itself did not contain the
    /// leaf, so it records nothing.
    pub(super) fn record_departed(&mut self, name: Name) {
        let Some(departed) = &self.departed else {
            return;
        };

        if self.description.vertex(name).history.is_some()
            && departed.iter().any(|active| active.name == name)
        {
            self.history.insert(name, departed.clone());
        }
    }

    /// Restores the history of the composite state `composite`, which is
    /// active, as a new segment inside it.
    ///
    /// The restoration removes the record. A second restoration before the
    /// next exit of the composite state enters it by default.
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
