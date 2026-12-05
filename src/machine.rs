use crate::StateTarget;

/// Name the leaf states, the exit points, the effects and the initial target of
/// a machine.
///
/// Blocking and awaitable machines share this trait, and `#[state_machine]`
/// implements it for every machine it generates. The traits that run a machine,
/// [`blocking::IntoStateMachine`](crate::blocking::IntoStateMachine) and its
/// counterpart in the `awaitable` module, build on it. Code that only needs the
/// items below can therefore be generic over `Machine` and accept a machine of
/// either mode.
///
/// # Examples
///
/// A hand-written blocking machine with a single state:
///
/// ```
/// use core::convert::Infallible;
///
/// use sotu::blocking::{IntoStateMachine, State};
/// use sotu::{Machine, Outcome, StateTarget, Target};
///
/// struct Lamp;
///
/// #[derive(Eq, PartialEq, Debug)]
/// enum LampState {
///     Off,
/// }
///
/// impl Machine for Lamp {
///     type State = LampState;
///     type ExitPoint = Infallible;
///     type Effect = ();
///     type Mounts = ();
///
///     fn initial() -> StateTarget<Self> {
///         LampState::Off.into()
///     }
/// }
///
/// impl From<LampState> for StateTarget<Lamp> {
///     fn from(leaf: LampState) -> Self {
///         StateTarget::new(leaf)
///     }
/// }
///
/// impl From<LampState> for Target<Lamp> {
///     fn from(leaf: LampState) -> Self {
///         Target::State(StateTarget::new(leaf))
///     }
/// }
///
/// impl IntoStateMachine for Lamp {
///     type Event = ();
///     type Context<'ctx, 'data: 'ctx> = ();
///     type Superstate<'sub> = ();
/// }
///
/// impl State<Lamp> for LampState {
///     fn call_handler<'ctx, 'data: 'ctx>(
///         &mut self,
///         _shared_storage: &mut Lamp,
///         _event: &(),
///         _context: &mut (),
///     ) -> Outcome<Lamp> {
///         Outcome::Handled
///     }
/// }
///
/// assert_eq!(Lamp::initial().into_leaf(), LampState::Off);
/// ```
pub trait Machine: Sized {
    /// The leaf states of the machine.
    type State;

    /// The exit points through which the machine can be left.
    type ExitPoint;

    /// The values that a transition carries and the machine's `call_effect`
    /// runs.
    ///
    /// A machine without effects uses `()`.
    type Effect;

    /// The machines mounted in `Self`.
    ///
    /// Hand-written machines write `type Mounts = ();`. Generated machines set
    /// it themselves.
    type Mounts: crate::private::Mounts<Self>;

    /// Return the vertex the machine starts in, as a [`StateTarget`] of this
    /// machine.
    ///
    /// The target holds the leaf state the machine is in once it has started.
    /// The machine enters only that leaf and the superstates above it, so a
    /// target that names a composite node starts the machine in the node's
    /// leaf.
    fn initial() -> StateTarget<Self>;

    /// Return the effect of the initial transition of this machine, or `None`
    /// if the transition has no effect.
    ///
    /// The machine runs the effect through its `call_effect` on every
    /// initialization and restart, before the first entry action. Initializing
    /// a deserialized machine restores a configuration and does not run it.
    /// A machine that mounts this one takes the same initial transition when it
    /// enters the mount by default, that is, when the node that the target of a
    /// transition names is the mount node or a superstate enclosing it. It runs
    /// the effect through this machine's `call_effect` after the mount's entry
    /// action.
    ///
    /// The effect is never stored: it is evaluated each time it runs, also
    /// when an interrupted run starts over. The effect and the target that
    /// [`initial`](Machine::initial) returns describe one transition and must
    /// agree. Results that disagree, or differ between evaluations, are a logic
    /// error. They cause neither undefined behavior nor a panic, but which
    /// effects run is unspecified.
    ///
    /// The default implementation returns `None`.
    fn initial_effect() -> Option<Self::Effect> {
        None
    }
}
