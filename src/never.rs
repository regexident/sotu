use crate::{CompositeNode, HistoryKind, Machine, Target};

/// A type without values.
///
/// A machine uses `Never` for each feature it does not have. A machine with
/// the error type `Never` has no failure path, because no value of the type
/// exists to return. A machine with `Never` as its `CompositeState` has no
/// composite states, and `Never` implements [`CompositeNode`] for that case.
///
/// The standard `!` type is not available on stable Rust, so this enum has
/// the same role.
#[derive(Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash, Debug)]
pub enum Never {}

impl<M: Machine> CompositeNode<M> for Never {
    fn parent(self) -> Option<Self> {
        match self {}
    }

    fn initial(self) -> Target<M> {
        match self {}
    }

    fn history(self) -> Option<HistoryKind> {
        match self {}
    }

    fn history_default(self) -> Option<Target<M>> {
        match self {}
    }
}
