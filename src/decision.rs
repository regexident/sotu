use core::fmt;

use crate::private::{Mounts, NodeOutcome, TransitionKind};
use crate::{Machine, Target};

/// The result of dispatching an event along the active path of the machine `M`.
///
/// `StateExt::handle` in both modes and the blocking
/// [`SuperstateExt::handle`](crate::blocking::SuperstateExt::handle) return a
/// `Decision`. It records what the deciding node chose: the depth at which the
/// event is handled and the transition, if any. The transition has not been
/// carried out, so no exit action, effect, entry action or transition hook has
/// run for it.
///
/// `Decision<M>` implements [`Debug`](fmt::Debug) exactly when [`Target<M>`]
/// does.
///
/// # Examples
///
/// ```
/// use core::convert::Infallible;
///
/// use sotu::blocking::{IntoStateMachine, State, StateExt, Superstate};
/// use sotu::{Decision, Machine, Outcome, StateTarget, Target};
///
/// struct Lamp;
///
/// #[derive(PartialEq, Debug)]
/// enum Light {
///     Off,
///     On,
/// }
///
/// // The lamp has no superstates, so this type has no values.
/// enum NoSuperstate {}
///
/// impl Machine for Lamp {
///     type State = Light;
///     type ExitPoint = Infallible;
///     type Effect = ();
///     type Mounts = ();
///
///     fn initial() -> StateTarget<Self> {
///         StateTarget::new(Light::Off)
///     }
/// }
///
/// impl IntoStateMachine for Lamp {
///     type Event = ();
///     type Context<'ctx, 'data: 'ctx> = ();
///     type Superstate<'sub> = NoSuperstate;
/// }
///
/// impl State<Lamp> for Light {
///     fn call_handler<'ctx, 'data: 'ctx>(
///         &mut self,
///         _shared_storage: &mut Lamp,
///         _event: &(),
///         _context: &mut (),
///     ) -> Outcome<Lamp> {
///         Outcome::Transition(StateTarget::new(Light::On).into(), ())
///     }
///
///     fn superstate(&mut self) -> Option<NoSuperstate> {
///         None
///     }
/// }
///
/// impl Superstate<Lamp> for NoSuperstate {
///     fn call_handler<'ctx, 'data: 'ctx>(
///         &mut self,
///         _shared_storage: &mut Lamp,
///         _event: &(),
///         _context: &mut (),
///     ) -> Outcome<Lamp> {
///         match *self {}
///     }
///
///     fn superstate(&mut self) -> Option<NoSuperstate> {
///         match *self {}
///     }
///
///     fn same_state(&self, _other: &NoSuperstate) -> bool {
///         match *self {}
///     }
/// }
///
/// let decision: Decision<Lamp> = Light::Off.handle(&mut Lamp, (), &mut ());
///
/// assert_eq!(decision.handler_depth(), 1);
/// assert_eq!(
///     decision.target(),
///     Some(&Target::State(StateTarget::new(Light::On))),
/// );
/// assert!(!decision.is_local());
/// ```
pub struct Decision<M: Machine> {
    decided: Decided<M>,
    handler_depth: usize,
}

/// What the deciding node of a dispatch chose.
pub(crate) enum Decided<M: Machine> {
    /// The event is consumed without a transition.
    Handled,
    /// The machine is to move to `target`.
    Transition {
        /// The destination of the transition.
        target: Target<M>,
        /// Whether the transition is local, which only a state target can be.
        local: bool,
        /// The effects that run while the transition exits.
        exits: <M::Mounts as Mounts<M>>::Exits,
        /// The depth of the mount node whose exit point handler chose the
        /// terminate pseudostate. Levels deeper than it are exited before the
        /// machine terminates. `None` for every other transition.
        crossing_depth: Option<usize>,
    },
}

impl<M: Machine> Decision<M> {
    /// Return the depth of the node that handled the event or handles the
    /// transition, where a top-level node has depth 1.
    ///
    /// Returns `0` when the event was dropped past the top-level node or by an
    /// oversized mount deferral.
    pub fn handler_depth(&self) -> usize {
        self.handler_depth
    }

    /// Return the target of the transition, or `None` if the event was handled
    /// without a transition.
    pub fn target(&self) -> Option<&Target<M>> {
        match &self.decided {
            Decided::Handled => None,
            Decided::Transition { target, .. } => Some(target),
        }
    }

    /// Return `true` if the decision is a
    /// [`LocalTransition`](crate::Outcome::LocalTransition) to a state target.
    pub fn is_local(&self) -> bool {
        matches!(self.decided, Decided::Transition { local: true, .. })
    }

    /// Return the decision to consume an event at `handler_depth` without a
    /// transition.
    pub(crate) fn handled(handler_depth: usize) -> Self {
        Self {
            decided: Decided::Handled,
            handler_depth,
        }
    }

    /// Return the decision to move to `target`, handled by the node at
    /// `handler_depth`, running the effects of `exits`.
    ///
    /// `local` must be `false` unless `target` is a state target. A transition
    /// to the terminate pseudostate is built with
    /// [`terminate`](Decision::terminate).
    pub(crate) fn transition(
        target: Target<M>,
        local: bool,
        handler_depth: usize,
        exits: <M::Mounts as Mounts<M>>::Exits,
    ) -> Self {
        Self {
            decided: Decided::Transition {
                target,
                local,
                exits,
                crossing_depth: None,
            },
            handler_depth,
        }
    }

    /// Return the decision to terminate through the terminate pseudostate,
    /// chosen at `visited_depth`, running the effects of `exits`.
    ///
    /// `crossing_depth` is the depth of the mount node whose exit point handler
    /// chose the pseudostate, and then also the handler depth of the decision.
    pub(crate) fn terminate(
        visited_depth: usize,
        crossing_depth: Option<usize>,
        exits: <M::Mounts as Mounts<M>>::Exits,
    ) -> Self {
        Self {
            decided: Decided::Transition {
                target: Target::Terminate,
                local: false,
                exits,
                crossing_depth,
            },
            handler_depth: crossing_depth.unwrap_or(visited_depth),
        }
    }

    /// Return the decision taken by the completion of the node at `depth`,
    /// whose completion function produced `outcome`.
    ///
    /// The completing node handles its own completion event, so a transition
    /// is handled at `depth` less its handler offset and an outcome without a
    /// transition consumes the event at `depth`.
    pub(crate) fn completion(outcome: NodeOutcome<M>, depth: usize) -> Self {
        match outcome {
            NodeOutcome::Handled | NodeOutcome::Super | NodeOutcome::DeferToMount { .. } => {
                Self::handled(depth)
            }
            NodeOutcome::Transition {
                target,
                kind,
                handler_offset,
                exits,
            } => Self::transition(
                target.into(),
                kind == TransitionKind::Local,
                depth.saturating_sub(handler_offset),
                exits,
            ),
            NodeOutcome::ExitPoint(exit_point, exits) => {
                Self::transition(Target::ExitPoint(exit_point), false, depth, exits)
            }
            NodeOutcome::Terminate {
                exits,
                handler_offset,
            } => Self::terminate(
                depth,
                handler_offset.map(|offset| depth.saturating_sub(offset)),
                exits,
            ),
        }
    }

    /// Split the decision into what was chosen and the handler depth.
    pub(crate) fn into_parts(self) -> (Decided<M>, usize) {
        (self.decided, self.handler_depth)
    }
}

// The impl is written by hand because a derive would bound `M` itself, while
// only the types `M` names are stored.
impl<M: Machine> fmt::Debug for Decision<M>
where
    Target<M>: fmt::Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Decision")
            .field("handler_depth", &self.handler_depth())
            .field("target", &self.target())
            .field("is_local", &self.is_local())
            .finish()
    }
}
