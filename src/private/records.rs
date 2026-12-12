//! The record types that carry the effects of a transition of a machine with
//! mounts.
//!
//! The types are generic over the records of the mounted machines, so a parent
//! holds each child record opaquely and reaches it only through the child's
//! [`Mounts`](super::Mounts) operations.

use crate::outcome::Vertex;

// MARK: Exits

/// The exit effects recorded for one mounted machine.
///
/// `own` is the effect of the mount node itself and `inner` is the record of
/// the mounted machine, which the parent never inspects.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub struct MountExits<Own, Inner> {
    /// The effect of the mount node itself, if one is pending.
    pub own: Option<Own>,
    /// The record of the mounted machine, if one is pending.
    pub inner: Option<Inner>,
}

// MARK: Sums

/// A value of one of several mounted machines' records, nested as a list.
///
/// `Here` holds the record of the first machine in the list and `There` holds
/// a record of one of the remaining machines.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub enum RecordSum<Head, Tail> {
    /// A record of the first machine in the list.
    Here(Head),
    /// A record of one of the remaining machines in the list.
    There(Tail),
}

/// The end of a [`RecordSum`] list.
///
/// The type has no values, so a `RecordSum` that ends in it holds a record of
/// one of the machines before the end. Matching on a `RecordEnd` value takes
/// an empty `match`.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub enum RecordEnd {}

// MARK: Entries

/// The entry effects recorded for one mounted machine.
///
/// `effect` is the effect of the mount node itself, `vertex` says which node
/// of the mounted machine the entry reaches, and `inner` is the record of the
/// mounted machine, which the parent never inspects.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub struct MountEntry<Effect, Entries> {
    /// The effect of the mount node itself, if one is pending.
    pub effect: Option<Effect>,
    /// The node of the mounted machine that the entry reaches.
    pub vertex: EntryVertex,
    /// The record of the mounted machine.
    pub inner: Entries,
}

/// The node of a mounted machine that an entry names.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub enum EntryVertex {
    /// The vertex of the whole target applies inside the mounted machine.
    Inherit,
    /// The entry names this node of the mounted machine.
    Named(Vertex),
}

impl EntryVertex {
    /// Resolve the depth of the node this entry names inside the mounted
    /// machine.
    ///
    /// Depths count the levels of the mounted machine. `inherited` is the
    /// depth of the whole target's vertex as the mounted machine counts it,
    /// and `leaf_depth` is the depth of the leaf state. [`Inherit`] returns
    /// `inherited`, a named leaf returns `leaf_depth`, and a named composite
    /// returns its own depth.
    ///
    /// [`Inherit`]: EntryVertex::Inherit
    pub fn depth(self, inherited: usize, leaf_depth: usize) -> usize {
        match self {
            Self::Inherit => inherited,
            Self::Named(Vertex::Leaf) => leaf_depth,
            Self::Named(Vertex::Composite { depth }) => depth,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entry_vertex_resolves_depth() {
        let inherited = 5;
        let leaf_depth = 9;

        assert_eq!(EntryVertex::Inherit.depth(inherited, leaf_depth), 5);
        assert_eq!(
            EntryVertex::Named(Vertex::Leaf).depth(inherited, leaf_depth),
            9
        );
        assert_eq!(
            EntryVertex::Named(Vertex::Composite { depth: 2 }).depth(inherited, leaf_depth),
            2
        );
    }
}
