//! Pure functions that plan the exits and entries of a transition segment.
//!
//! The planner works on regions. A machine has one region for each composite
//! state and one top region, so a region is either `Some(composite)` or
//! `None` for the top region. A vertex belongs to the region that
//! properly contains it:
//!
//! - a state, a composite state or a submachine state belongs to the region of
//!   its parent
//! - a choice belongs to the region of the parent that
//!   [`Machine::choice_parent`](crate::Machine::choice_parent) names
//! - a history target of a composite state belongs to the region of that
//!   composite state
//! - a target made with [`Target::submachine`](crate::Target::submachine)
//!   belongs to the region of the parent that
//!   [`Machine::submachine_parent`] names
//!
//! The boundary of a segment is the innermost region that contains the source
//! vertex and the target vertex of the segment. The composite states below the
//! boundary that the segment leaves are the exit path. The composite states
//! below the boundary that lead to the target vertex are the entry path.
//! Neither path contains the vertex itself. The driver exits the active leaf
//! first and resolves the target vertex last.
//!
//! The planner calls no behavior of a machine. It needs no buffer, because it
//! finds each composite state of an entry path again by a walk from the target
//! upward. The cost of a path is quadratic in the depth of the hierarchy.
//! The planner does not depend on the way that a machine runs.
//!
//! The module [`step`] holds the values that the selection and the execution
//! of a transition pass to each other, and the decisions on them that need no
//! behavior call. The module [`history`] holds the functions that record the
//! leaf in the history of composite states and restore it. The drivers of both modes
//! share both modules.

mod history;
pub(crate) mod step;

use crate::target::Vertex;
use crate::{CompositeNode, Machine, StateNode};

pub(crate) use history::{
    keeps_leaf, may_keep_leaf, record_exit, record_step, restore, restore_record,
};
pub(crate) use step::{
    Answerer, Conclusion, Interruption, Kind, Recovery, Reported, Resumption, Selection,
    SelectionFailure, StepFailure, Stepped, WalkEnd, boundary, choice_boundary, completed,
    completion_target, continuation_boundary, failed, finish_recovery,
};

/// A region of a machine: the region of a composite state, or `None` for the
/// top region.
pub(crate) type Region<M> = Option<<M as Machine>::CompositeState>;

/// The reason why a local segment has no boundary.
///
/// A local segment needs a target that the source composite state properly
/// contains. This value reports any other target.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) struct IllFormedLocal;

// uml[impl sm.meta.ancestor-operation]
/// Returns `true` if `outer` is `inner` or contains `inner`.
///
/// The top region contains every region. A region that is not the top region
/// does not contain the top region.
///
/// The UML query `ancestor` has a body that returns `true` for every second
/// argument if the first argument is in the top region. This function follows
/// the documented purpose of the query: the second vertex encloses the first.
pub(crate) fn is_ancestor<M: Machine>(inner: Region<M>, outer: Region<M>) -> bool {
    let mut current = inner;

    loop {
        if current == outer {
            return true;
        }

        match current {
            Some(composite) => current = composite.parent(),
            None => return false,
        }
    }
}

// uml[impl sm.pseudo.history-applies-to-region]
/// Returns the region that `vertex` belongs to.
///
/// A vertex that leaves the machine, or that names no vertex of this machine,
/// belongs to the top region, so a segment that ends at it has the top region
/// as its boundary and exits every active state.
pub(crate) fn vertex_region<M: Machine>(vertex: &Vertex<M>) -> Region<M> {
    match vertex {
        Vertex::State(state) => state.parent(),
        Vertex::Composite(composite) => composite.parent(),
        Vertex::History(composite) => Some(*composite),
        Vertex::Choice(choice) => M::choice_parent(choice),
        Vertex::Submachine(entry) => M::submachine_parent(entry),
        Vertex::Exit(_) | Vertex::Terminate => None,
    }
}

// uml[impl sm.meta.least-common-ancestor-region]
// uml[impl sm.meta.least-common-ancestor-state]
/// Returns the innermost region that contains `first` and `second`.
///
/// Call it with the regions that two vertices belong to, to find the least
/// common ancestor region of the vertices. This region is the boundary of an
/// external segment.
///
/// A composite state and its region are the same item in this crate, because
/// a composite state has one region. For this reason the function also gives
/// the nearest composite state that contains two composite states, or the top
/// region if no composite state contains both.
pub(crate) fn common_region<M: Machine>(first: Region<M>, second: Region<M>) -> Region<M> {
    let mut candidate = first;

    while let Some(composite) = candidate {
        if is_ancestor::<M>(second, candidate) {
            return candidate;
        }

        candidate = composite.parent();
    }

    None
}

/// Returns the boundary of a local segment from `source` to a vertex in
/// `target`.
///
/// The boundary is `source` itself if `source` properly contains the target
/// vertex. This is the case if `target` is the region of `source` or a region
/// inside it. For any other target the function returns [`IllFormedLocal`].
/// The target `source` itself, a sibling of `source` and a vertex outside
/// `source` are such targets. The driver then runs the segment as an external
/// segment.
pub(crate) fn local_boundary<M: Machine>(
    source: M::CompositeState,
    target: Region<M>,
) -> Result<Region<M>, IllFormedLocal> {
    if is_ancestor::<M>(target, Some(source)) {
        Ok(Some(source))
    } else {
        Err(IllFormedLocal)
    }
}

/// Returns the composite states that a segment exits below `boundary`,
/// innermost first.
///
/// Give `active` as the region of the active leaf, which is the parent of the
/// leaf. The path starts at `active` and ends below `boundary`. It is empty if
/// `active` is `boundary`. The boundary of a segment contains the active leaf,
/// so `boundary` must contain `active`. A debug build asserts this. If
/// `boundary` does not contain `active`, a release build gives every composite
/// state up to the top region.
pub(crate) fn exit_path<M: Machine>(active: Region<M>, boundary: Region<M>) -> ExitPath<M> {
    debug_assert!(
        is_ancestor::<M>(active, boundary),
        "the boundary of a segment contains the active leaf"
    );

    ExitPath {
        next: active,
        boundary,
    }
}

/// Returns the composite states that a segment enters below `boundary` on the
/// way to a vertex in `target`, outermost first.
///
/// The path ends with `target` if `target` is the region of a composite state.
/// It is empty if `target` is `boundary`. The boundary of a segment contains the
/// target vertex, so `boundary` must contain `target`. A debug build asserts
/// this. If `boundary` does not contain `target`, a release build gives an
/// empty path.
pub(crate) fn entry_path<M: Machine>(boundary: Region<M>, target: Region<M>) -> EntryPath<M> {
    debug_assert!(
        is_ancestor::<M>(target, boundary),
        "the boundary of a segment contains the target vertex"
    );

    EntryPath {
        entered: boundary,
        target,
    }
}

// uml[impl sm.evt.exit-to-common-ancestor]
/// The composite states that a segment exits, innermost first.
///
/// [`exit_path`] makes this iterator.
pub(crate) struct ExitPath<M: Machine> {
    next: Region<M>,
    boundary: Region<M>,
}

impl<M: Machine> Iterator for ExitPath<M> {
    type Item = M::CompositeState;

    fn next(&mut self) -> Option<Self::Item> {
        if self.next == self.boundary {
            return None;
        }

        let composite = self.next?;
        self.next = composite.parent();

        Some(composite)
    }
}

// uml[impl sm.evt.enter-below-common-ancestor]
/// The composite states that a segment enters, outermost first.
///
/// [`entry_path`] makes this iterator. It holds no buffer. Each step walks up
/// from the target to the composite state directly below the composite state
/// that the iterator returned last.
pub(crate) struct EntryPath<M: Machine> {
    entered: Region<M>,
    target: Region<M>,
}

impl<M: Machine> Iterator for EntryPath<M> {
    type Item = M::CompositeState;

    fn next(&mut self) -> Option<Self::Item> {
        if self.entered == self.target {
            return None;
        }

        let mut candidate = self.target?;

        while candidate.parent() != self.entered {
            candidate = candidate.parent()?;
        }

        self.entered = Some(candidate);

        Some(candidate)
    }
}

#[cfg(test)]
mod tests;
