/// The result of a state, superstate or mount handler.
///
/// `Handled` consumes the event. `Super` defers the event to the parent
/// node; a `Super` returned past the top-level nodes of the root machine
/// counts as handled. `Transition` performs an external transition to the
/// given [`Target`], while `LocalTransition` performs a local transition to it.
/// A target that names the exit point `X` leaves the machine through that exit
/// point with either variant. `X` defaults to
/// [`Infallible`](core::convert::Infallible) for machines without exit
/// points.
///
/// # Examples
///
/// ```
/// use sotu::Outcome;
///
/// let outcome: Outcome<u8> = Outcome::Transition(3.into());
///
/// assert_eq!(outcome, Outcome::Transition(3.into()));
/// assert_ne!(outcome, Outcome::LocalTransition(3.into()));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Outcome<S, X = core::convert::Infallible> {
    /// Consume the event.
    Handled,
    /// Defer the event to the parent node.
    Super,
    /// Transition externally to the target.
    Transition(Target<S, X>),
    /// Transition locally to the target.
    LocalTransition(Target<S, X>),
}

// MARK: Targets

/// The destination of a transition: a state of the machine or one of its exit
/// points.
///
/// A leaf state converts into a `Target` through [`From`], so a handler can
/// write `leaf.into()` wherever a target is expected. The exit point type `X`
/// defaults to [`Infallible`](core::convert::Infallible) for machines without
/// exit points.
///
/// # Examples
///
/// ```
/// use sotu::{StateTarget, Target};
///
/// let target: Target<u8> = 3u8.into();
///
/// assert_eq!(target, Target::State(StateTarget::from(3u8)));
/// assert_ne!(Target::<u8, u8>::ExitPoint(3), Target::State(StateTarget::from(3u8)));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Target<S, X = core::convert::Infallible> {
    /// Transition to a state of the machine.
    State(StateTarget<S>),
    /// Leave the machine through the given exit point.
    ExitPoint(X),
}

/// A transition target that names a state of the machine.
///
/// The target holds the leaf state the machine is in once the transition has
/// completed, together with the vertex the transition names. The vertex is
/// either the leaf itself or a composite node that the machine enters down to
/// that leaf. Two state targets are equal exactly when both their leaves and
/// their vertices are equal, so targets that reach the same leaf through
/// different vertices are distinct.
///
/// A target built from a leaf with [`From`] names the leaf itself.
///
/// # Examples
///
/// ```
/// use sotu::StateTarget;
///
/// let target = StateTarget::from(7u8);
///
/// assert_eq!(target.leaf(), &7u8);
/// assert_eq!(target.into_leaf(), 7u8);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct StateTarget<S> {
    leaf: S,
    vertex: Vertex,
}

/// The node a [`StateTarget`] names.
///
/// `Composite` stores the depth of the named node in the machine that built
/// the target, where a top-level node has depth 1. Mounting a machine shifts
/// the depth by the depth of the mount, so the depth is always counted from
/// the top of the outermost machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Vertex {
    /// The leaf state itself.
    Leaf,
    /// The composite node at the given depth.
    Composite { depth: usize },
}

impl<S> StateTarget<S> {
    /// Return a target that names `vertex` and is entered at `leaf`.
    pub(crate) fn new(leaf: S, vertex: Vertex) -> Self {
        Self { leaf, vertex }
    }

    /// Split the target into its leaf and the vertex it names.
    pub(crate) fn into_parts(self) -> (S, Vertex) {
        (self.leaf, self.vertex)
    }

    /// Return a mutable reference to the leaf state the transition ends in.
    pub(crate) fn leaf_mut(&mut self) -> &mut S {
        &mut self.leaf
    }

    /// Return the depth of the node the target names, given the depth of its
    /// leaf.
    ///
    /// A target that names its leaf has the depth of that leaf. A target that
    /// names a composite node has the depth stored in the vertex.
    pub(crate) fn vertex_depth(&self, leaf_depth: usize) -> usize {
        match self.vertex {
            Vertex::Leaf => leaf_depth,
            Vertex::Composite { depth } => depth,
        }
    }

    /// Return a reference to the leaf state the transition ends in.
    pub fn leaf(&self) -> &S {
        &self.leaf
    }

    /// Return the leaf state the transition ends in, consuming the target.
    pub fn into_leaf(self) -> S {
        self.leaf
    }
}

impl<S> From<S> for StateTarget<S> {
    fn from(leaf: S) -> Self {
        Self::new(leaf, Vertex::Leaf)
    }
}

impl<S, X> From<S> for Target<S, X> {
    fn from(leaf: S) -> Self {
        Self::State(StateTarget::from(leaf))
    }
}

impl<S, X> From<StateTarget<S>> for Target<S, X> {
    fn from(target: StateTarget<S>) -> Self {
        Self::State(target)
    }
}
