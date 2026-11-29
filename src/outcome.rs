/// The result of a state, superstate or mount handler.
///
/// `Handled` consumes the event. `Super` defers the event to the parent
/// node; a `Super` returned past the top-level nodes of the root machine
/// counts as handled. `Transition` and `LocalTransition` move to the given
/// [`Target`] and differ in which nodes they exit and enter, following the
/// external and local transition kinds of UML state machines. A target that
/// names the exit point `X` leaves the machine through that exit point. `X`
/// defaults to [`Infallible`](core::convert::Infallible) for machines without
/// exit points.
///
/// # Transition kinds
///
/// The handling node is the node whose handler returns the outcome. It is the
/// active leaf state, or a superstate or mount when the leaf defers the event
/// with `Super`. The target names a vertex, which is a leaf state or a
/// composite node, and the machine ends in the leaf that the target holds.
///
/// `Transition` is the external kind. It exits the active leaf and every node
/// above it up to, but excluding, the deepest node that is an ancestor of both
/// the handling node and the target vertex, and it enters the nodes below that
/// node down to the target's leaf. When the deepest shared node is the handling
/// node or the target vertex itself, that node is exited and entered as well.
/// This is the case when the target is the handling node, an ancestor of it, or
/// a node inside it. A leaf that handles an event itself and moves to a sibling
/// leaf leaves their superstate active, and a transition to the active leaf
/// exits and enters that leaf.
///
/// `LocalTransition` is the local kind. It is meant for a superstate or mount
/// that handles an event with a target strictly inside it. Every active node
/// below the handling node is exited, the handling node stays active and runs
/// no action, and the nodes below it on the path to the target's leaf are
/// entered.
///
/// A local transition is ill-formed when it is returned by a leaf state, names
/// a target outside the handling node, names the handling node itself, names
/// an exit point, or names the terminate pseudostate. Release builds treat an
/// ill-formed local transition exactly as a `Transition` to the same target.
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
///
/// # Panics
///
/// A machine panics in debug builds when it handles an ill-formed
/// `LocalTransition`, with one of the messages
/// `local transition from a leaf state`,
/// `local transition to a target outside its source`,
/// `local transition to its own source`,
/// `local transition to an exit point` or
/// `local transition to the terminate pseudostate`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Outcome<S, X = core::convert::Infallible> {
    /// Consume the event.
    Handled,
    /// Defer the event to the parent node.
    Super,
    /// Transition to the target as an external transition.
    Transition(Target<S, X>),
    /// Transition to a target strictly inside the handling node as a local
    /// transition.
    LocalTransition(Target<S, X>),
}

// MARK: Targets

/// The destination of a transition: a state of the machine, one of its exit
/// points or the terminate pseudostate.
///
/// A leaf state or a [`StateTarget`] converts into a `Target` through [`From`],
/// so a handler can write `leaf.into()` wherever a target is expected. A mounted
/// machine that returns an exit point hands it to the exit point handler of its
/// parent, and an exit point that reaches the root machine terminates it. The
/// exit point type `X` defaults to [`Infallible`](core::convert::Infallible) for
/// machines without exit points.
///
/// [`Terminate`](Target::Terminate) ends the root machine from any depth. It
/// passes every mount boundary unchanged and skips the exit point handlers on
/// the way. It runs no exit action, no exit point handler and no transition
/// hook, and the machine records
/// [`Termination::Terminated`](crate::Termination::Terminated).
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
    /// Reach the terminate pseudostate, which every machine has.
    ///
    /// Terminates the root machine without running any exit action.
    Terminate,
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
/// A target built from a leaf with [`From`] names the leaf itself. The
/// constructors that the macros generate for superstates and mounts return
/// targets that name the composite node, so a `Transition` to one from inside
/// that node exits and enters the node.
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
