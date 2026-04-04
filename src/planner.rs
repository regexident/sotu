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

#![cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "only the tests call the planner, because no driver exists yet"
    )
)]

use crate::{CompositeNode, Machine};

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

#[cfg(test)]
mod tests;
