use core::fmt;
use core::hash::{Hash, Hasher};
use core::mem;

use crate::Machine;
use crate::private::Mounts;

/// The result of a state, superstate or mount handler of the machine `M`.
///
/// `Handled` consumes the event. `Super` defers the event to the parent
/// node; a `Super` returned past the top-level nodes of the root machine
/// counts as handled. `Transition` and `LocalTransition` move to the given
/// [`Target`] and differ in which nodes they exit and enter, following the
/// external and local transition kinds of UML state machines. Both carry an
/// effect, a value of [`Machine::Effect`]. A target that names an exit point, a
/// value of [`Machine::ExitPoint`], leaves the machine through that exit point.
///
/// `Outcome<M>` implements [`Debug`](fmt::Debug), [`Clone`], [`Copy`],
/// [`PartialEq`], [`Eq`] and [`Hash`] exactly when [`Machine::State`],
/// [`Machine::ExitPoint`], [`Machine::Effect`] and the effect types of all
/// machines mounted in `M`, directly or indirectly, implement the trait,
/// whether or not `M` does.
///
/// # Effects
///
/// The effect of a transition runs after its exit actions and before its entry
/// actions, through the machine's `call_effect`, which receives a reference to
/// the value. A transition to an exit point runs the effect after the exit
/// actions, and one to the terminate pseudostate runs the effect without any
/// exit action, apart from the crossing described for [`Target`]. Code that a
/// handler runs before it returns the outcome runs before any exit action. The
/// effect of a machine without effects is `()`. The crate documentation lists
/// every step of a transition in
/// [Order of a transition](crate#order-of-a-transition).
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
/// use sotu::{Machine, Outcome, StateTarget};
///
/// struct Lamp;
///
/// impl Machine for Lamp {
///     type State = u8;
///     type Event = ();
///     type Context<'ctx, 'data: 'ctx> = ();
///     type ExitPoint = u8;
///     type Effect = ();
///     type Mounts = ();
///
///     fn initial() -> StateTarget<Self> {
///         StateTarget::new(0)
///     }
/// }
///
/// let outcome: Outcome<Lamp> = Outcome::Transition(StateTarget::new(3).into(), ());
///
/// assert_eq!(outcome, Outcome::Transition(StateTarget::new(3).into(), ()));
/// assert_ne!(outcome, Outcome::LocalTransition(StateTarget::new(3).into(), ()));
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
pub enum Outcome<M: Machine> {
    /// Consume the event.
    Handled,
    /// Defer the event to the parent node.
    Super,
    /// Transition to the target as an external transition, running the effect.
    Transition(Target<M>, M::Effect),
    /// Transition to a target strictly inside the handling node as a local
    /// transition, running the effect.
    LocalTransition(Target<M>, M::Effect),
}

// MARK: Targets

/// The destination of a transition of the machine `M`: one of its states, one of
/// its exit points or the terminate pseudostate.
///
/// A [`StateTarget`] converts into a `Target` through [`From`]. Every machine
/// that `#[state_machine]` generates also provides `From<State>` for its leaf
/// states, so a handler can write `leaf.into()` wherever a target is expected.
/// A hand-written machine can implement the same conversion for its leaf type.
///
/// A mounted machine that returns an exit point hands it to the exit point
/// handler of its parent, and an exit point that reaches the root machine
/// terminates it.
///
/// [`Terminate`](Target::Terminate) ends the root machine from any depth. It
/// passes every mount boundary unchanged and skips the exit point handlers on
/// the way. It runs the effect of the transition, but no exit action, no exit
/// point handler and no transition hook, and the machine records
/// [`Termination::Terminated`](crate::Termination::Terminated).
///
/// As an exception, an exit point handler that answers an exit point with
/// `Terminate` first exits the levels below its mount node, innermost first,
/// which runs their exit actions. The mount node and the levels above it run
/// none.
///
/// `Target<M>` implements [`Debug`](fmt::Debug), [`Clone`], [`Copy`],
/// [`PartialEq`], [`Eq`] and [`Hash`] exactly when [`Machine::State`],
/// [`Machine::ExitPoint`] and the effect types of all machines mounted in `M`,
/// directly or indirectly, implement the trait, whether or not `M` does.
///
/// # Examples
///
/// ```
/// use sotu::{Machine, StateTarget, Target};
///
/// struct Lamp;
///
/// impl Machine for Lamp {
///     type State = u8;
///     type Event = ();
///     type Context<'ctx, 'data: 'ctx> = ();
///     type ExitPoint = u8;
///     type Effect = ();
///     type Mounts = ();
///
///     fn initial() -> StateTarget<Self> {
///         StateTarget::new(0)
///     }
/// }
///
/// let target: Target<Lamp> = StateTarget::new(3).into();
///
/// assert_eq!(target, Target::State(StateTarget::new(3)));
/// assert_ne!(Target::<Lamp>::ExitPoint(3), target);
/// ```
pub enum Target<M: Machine> {
    /// Transition to a state of the machine.
    State(StateTarget<M>),
    /// Leave the machine through the given exit point.
    ExitPoint(M::ExitPoint),
    /// Reach the terminate pseudostate, which every machine has.
    ///
    /// Terminates the root machine. The only exit actions that run are those of
    /// the levels below the mount node of an exit point handler that returns
    /// this target.
    Terminate,
}

/// A transition target that names a state of the machine `M`.
///
/// The target holds the leaf state the machine is in once the transition has
/// completed, together with the vertex the transition names. The vertex is
/// either the leaf itself or a composite node that the machine enters down to
/// that leaf. A target of a machine with mounts can also carry entry effects
/// that run while the machine enters it. Two state targets are equal exactly
/// when their leaves, their vertices and the entry effects they carry are
/// equal, so targets that reach the same leaf through different vertices are
/// distinct.
///
/// A target built with [`StateTarget::new`] names the leaf itself. The
/// constructors that the macros generate for superstates and mounts return
/// targets that name the composite node, so a `Transition` to one from inside
/// that node exits and enters the node.
///
/// Every machine that `#[state_machine]` generates provides `From<State>` for
/// its leaf states, which builds the same target as [`StateTarget::new`].
///
/// `StateTarget<M>` implements [`Debug`](fmt::Debug), [`Clone`], [`Copy`],
/// [`PartialEq`], [`Eq`] and [`Hash`] exactly when [`Machine::State`] and the
/// effect types of all machines mounted in `M`, directly or indirectly,
/// implement the trait, whether or not `M` does.
///
/// # Examples
///
/// ```
/// use sotu::{Machine, StateTarget};
///
/// struct Lamp;
///
/// impl Machine for Lamp {
///     type State = u8;
///     type Event = ();
///     type Context<'ctx, 'data: 'ctx> = ();
///     type ExitPoint = u8;
///     type Effect = ();
///     type Mounts = ();
///
///     fn initial() -> StateTarget<Self> {
///         StateTarget::new(0)
///     }
/// }
///
/// let target = StateTarget::<Lamp>::new(7);
///
/// assert_eq!(target.leaf(), &7u8);
/// assert_eq!(target.into_leaf(), 7u8);
/// ```
pub struct StateTarget<M: Machine> {
    leaf: M::State,
    vertex: Vertex,
    entries: <M::Mounts as Mounts<M>>::Entries,
}

/// The node a [`StateTarget`] names.
///
/// `Composite` stores the depth of the named node in the machine that built
/// the target, where a top-level node has depth 1. Mounting a machine shifts
/// the depth by the depth of the mount, so the depth is always counted from
/// the top of the outermost machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Vertex {
    /// The leaf state itself.
    Leaf,
    /// The composite node at the given depth.
    Composite { depth: usize },
}

impl<M: Machine> StateTarget<M> {
    /// Return a target that names the leaf state `leaf`.
    pub fn new(leaf: M::State) -> Self {
        Self::with_vertex(leaf, Vertex::Leaf)
    }

    /// Return a target that names `vertex` and is entered at `leaf`.
    pub(crate) fn with_vertex(leaf: M::State, vertex: Vertex) -> Self {
        Self::with_entries(leaf, vertex, <M::Mounts as Mounts<M>>::no_entries())
    }

    /// Return a target that names `vertex`, is entered at `leaf` and carries
    /// the entry effects of `entries`.
    pub(crate) fn with_entries(
        leaf: M::State,
        vertex: Vertex,
        entries: <M::Mounts as Mounts<M>>::Entries,
    ) -> Self {
        Self {
            leaf,
            vertex,
            entries,
        }
    }

    /// Split the target into its leaf, the vertex it names and the entry
    /// effects it carries.
    pub(crate) fn into_parts(self) -> (M::State, Vertex, <M::Mounts as Mounts<M>>::Entries) {
        (self.leaf, self.vertex, self.entries)
    }

    /// Return a mutable reference to the leaf state the transition ends in.
    pub(crate) fn leaf_mut(&mut self) -> &mut M::State {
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
    pub fn leaf(&self) -> &M::State {
        &self.leaf
    }

    /// Return the leaf state the transition ends in, consuming the target.
    pub fn into_leaf(self) -> M::State {
        self.leaf
    }
}

impl<M: Machine> From<StateTarget<M>> for Target<M> {
    fn from(target: StateTarget<M>) -> Self {
        Self::State(target)
    }
}

// MARK: Standard Traits

// The impls are written by hand because a derive would bound `M` itself, while
// only the types `M` names are stored.

impl<M: Machine> fmt::Debug for Outcome<M>
where
    M::State: fmt::Debug,
    M::ExitPoint: fmt::Debug,
    M::Effect: fmt::Debug,
    <M::Mounts as Mounts<M>>::Entries: fmt::Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Handled => f.write_str("Handled"),
            Self::Super => f.write_str("Super"),
            Self::Transition(target, effect) => f
                .debug_tuple("Transition")
                .field(target)
                .field(effect)
                .finish(),
            Self::LocalTransition(target, effect) => f
                .debug_tuple("LocalTransition")
                .field(target)
                .field(effect)
                .finish(),
        }
    }
}

impl<M: Machine> Clone for Outcome<M>
where
    M::State: Clone,
    M::ExitPoint: Clone,
    M::Effect: Clone,
    <M::Mounts as Mounts<M>>::Entries: Clone,
{
    fn clone(&self) -> Self {
        match self {
            Self::Handled => Self::Handled,
            Self::Super => Self::Super,
            Self::Transition(target, effect) => Self::Transition(target.clone(), effect.clone()),
            Self::LocalTransition(target, effect) => {
                Self::LocalTransition(target.clone(), effect.clone())
            }
        }
    }
}

impl<M: Machine> Copy for Outcome<M>
where
    M::State: Copy,
    M::ExitPoint: Copy,
    M::Effect: Copy,
    <M::Mounts as Mounts<M>>::Entries: Copy,
{
}

impl<M: Machine> PartialEq for Outcome<M>
where
    M::State: PartialEq,
    M::ExitPoint: PartialEq,
    M::Effect: PartialEq,
    <M::Mounts as Mounts<M>>::Entries: PartialEq,
{
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Handled, Self::Handled) | (Self::Super, Self::Super) => true,
            (Self::Transition(first, first_effect), Self::Transition(second, second_effect))
            | (
                Self::LocalTransition(first, first_effect),
                Self::LocalTransition(second, second_effect),
            ) => first == second && first_effect == second_effect,
            _ => false,
        }
    }
}

impl<M: Machine> Eq for Outcome<M>
where
    M::State: Eq,
    M::ExitPoint: Eq,
    M::Effect: Eq,
    <M::Mounts as Mounts<M>>::Entries: Eq,
{
}

impl<M: Machine> Hash for Outcome<M>
where
    M::State: Hash,
    M::ExitPoint: Hash,
    M::Effect: Hash,
    <M::Mounts as Mounts<M>>::Entries: Hash,
{
    fn hash<H: Hasher>(&self, state: &mut H) {
        mem::discriminant(self).hash(state);

        match self {
            Self::Handled | Self::Super => {}
            Self::Transition(target, effect) | Self::LocalTransition(target, effect) => {
                target.hash(state);
                effect.hash(state);
            }
        }
    }
}

impl<M: Machine> fmt::Debug for Target<M>
where
    M::State: fmt::Debug,
    M::ExitPoint: fmt::Debug,
    <M::Mounts as Mounts<M>>::Entries: fmt::Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::State(target) => f.debug_tuple("State").field(target).finish(),
            Self::ExitPoint(exit_point) => f.debug_tuple("ExitPoint").field(exit_point).finish(),
            Self::Terminate => f.write_str("Terminate"),
        }
    }
}

impl<M: Machine> Clone for Target<M>
where
    M::State: Clone,
    M::ExitPoint: Clone,
    <M::Mounts as Mounts<M>>::Entries: Clone,
{
    fn clone(&self) -> Self {
        match self {
            Self::State(target) => Self::State(target.clone()),
            Self::ExitPoint(exit_point) => Self::ExitPoint(exit_point.clone()),
            Self::Terminate => Self::Terminate,
        }
    }
}

impl<M: Machine> Copy for Target<M>
where
    M::State: Copy,
    M::ExitPoint: Copy,
    <M::Mounts as Mounts<M>>::Entries: Copy,
{
}

impl<M: Machine> PartialEq for Target<M>
where
    M::State: PartialEq,
    M::ExitPoint: PartialEq,
    <M::Mounts as Mounts<M>>::Entries: PartialEq,
{
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::State(first), Self::State(second)) => first == second,
            (Self::ExitPoint(first), Self::ExitPoint(second)) => first == second,
            (Self::Terminate, Self::Terminate) => true,
            _ => false,
        }
    }
}

impl<M: Machine> Eq for Target<M>
where
    M::State: Eq,
    M::ExitPoint: Eq,
    <M::Mounts as Mounts<M>>::Entries: Eq,
{
}

impl<M: Machine> Hash for Target<M>
where
    M::State: Hash,
    M::ExitPoint: Hash,
    <M::Mounts as Mounts<M>>::Entries: Hash,
{
    fn hash<H: Hasher>(&self, state: &mut H) {
        mem::discriminant(self).hash(state);

        match self {
            Self::State(target) => target.hash(state),
            Self::ExitPoint(exit_point) => exit_point.hash(state),
            Self::Terminate => {}
        }
    }
}

impl<M: Machine> fmt::Debug for StateTarget<M>
where
    M::State: fmt::Debug,
    <M::Mounts as Mounts<M>>::Entries: fmt::Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut debug = f.debug_struct("StateTarget");

        debug
            .field("leaf", &self.leaf)
            .field("vertex", &self.vertex);

        if !<M::Mounts as Mounts<M>>::has_no_entries(&self.entries) {
            debug.field("entries", &self.entries);
        }

        debug.finish()
    }
}

impl<M: Machine> Clone for StateTarget<M>
where
    M::State: Clone,
    <M::Mounts as Mounts<M>>::Entries: Clone,
{
    fn clone(&self) -> Self {
        Self::with_entries(self.leaf.clone(), self.vertex, self.entries.clone())
    }
}

impl<M: Machine> Copy for StateTarget<M>
where
    M::State: Copy,
    <M::Mounts as Mounts<M>>::Entries: Copy,
{
}

impl<M: Machine> PartialEq for StateTarget<M>
where
    M::State: PartialEq,
    <M::Mounts as Mounts<M>>::Entries: PartialEq,
{
    fn eq(&self, other: &Self) -> bool {
        self.leaf == other.leaf && self.vertex == other.vertex && self.entries == other.entries
    }
}

impl<M: Machine> Eq for StateTarget<M>
where
    M::State: Eq,
    <M::Mounts as Mounts<M>>::Entries: Eq,
{
}

impl<M: Machine> Hash for StateTarget<M>
where
    M::State: Hash,
    <M::Mounts as Mounts<M>>::Entries: Hash,
{
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.leaf.hash(state);
        self.vertex.hash(state);
        self.entries.hash(state);
    }
}
