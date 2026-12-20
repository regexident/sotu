use core::fmt;

use crate::Machine;

// sotu[impl vp.deferred-storage]
/// The result of a call that handled one event without a failure.
///
/// The call returns after the run-to-completion step. Each response says
/// whether the configuration can have changed. [`Response::Consumed`],
/// [`Response::Discarded`] and [`Response::Deferred`] leave it as it was.
/// [`Response::Transitioned`] can change it. [`Response::Terminated`] removes
/// it: the machine has no configuration afterwards.
///
/// A machine keeps no deferred events. A state that defers an event answers
/// [`Outcome::Defer`](crate::Outcome::Defer), and the call returns the event in
/// [`Response::Deferred`]. The caller stores it.
///
/// The new configuration can handle an event that the old one deferred. The
/// caller sends each stored event again after each of these results:
///
/// - A call of `handle` that returned [`Response::Transitioned`].
/// - A call of `handle` that returned [`Failure::Execution`] with `recovered`
///   set to `true`. The machine is active in the configuration that the
///   recovery target entered.
/// - A call of `handle` that returned [`Failure::Completion`]. The machine
///   stays active in the state that it entered before the completion function
///   failed.
/// - A call of `reset` or `try_reset` after which the machine is active.
/// - The call of `resume` that returns the machine.
///
/// If a state still defers the event, the call returns it again. A recalled
/// event can cause a transition. In this case the caller sends the stored
/// events again after that call too.
///
/// [`Failure::Execution`]: crate::Failure::Execution
/// [`Failure::Completion`]: crate::Failure::Completion
///
/// # Examples
///
/// A printer defers a print job while it warms up. The caller stores the job
/// in an array and sends it again when the printer is ready.
///
/// ```
/// use sotu::blocking::{Behavior, Uninitialized};
/// use sotu::prelude::*;
/// use sotu::{StateKind, StateNode};
///
/// struct Printer;
///
/// #[derive(PartialEq, Eq, Debug)]
/// enum Mode {
///     Warming,
///     Ready,
/// }
///
/// #[derive(PartialEq, Eq, Debug)]
/// enum Signal {
///     Heated,
///     Print,
/// }
///
/// # impl Machine for Printer {
/// #     type State = Mode;
/// #     type CompositeState = Never;
/// #     type Choice = Never;
/// #     type SubmachineEntry = Never;
/// #     type History = ();
/// #     type Event = Signal;
/// #     type Context<'ctx, 'data: 'ctx> = ();
/// #     type Effect = Never;
/// #     type Error = Never;
/// #     type EntryPoint = Never;
/// #     type ExitPoint = Never;
/// #
/// #     fn initial() -> Target<Self> {
/// #         Target::state(Mode::Warming)
/// #     }
/// #
/// #     fn entry_point(entry_point: Never) -> Target<Self> {
/// #         match entry_point {}
/// #     }
/// #
/// #     fn choice_parent(choice: &Never) -> Option<Never> {
/// #         match *choice {}
/// #     }
/// # }
/// #
/// # impl StateNode<Printer> for Mode {
/// #     fn parent(&self) -> Option<Never> {
/// #         None
/// #     }
/// #
/// #     fn kind(&self) -> StateKind {
/// #         StateKind::Simple
/// #     }
/// # }
/// #
/// impl Behavior for Printer {
///     fn state_event(
///         &mut self,
///         state: &mut Mode,
///         event: &Signal,
///         _context: &mut (),
///     ) -> Result<Outcome<Self>, Never> {
///         Ok(match (&*state, event) {
///             (Mode::Warming, Signal::Heated) => Transition(Target::state(Mode::Ready)),
///             (Mode::Warming, Signal::Print) => Defer,
///             (Mode::Ready, Signal::Print) => Handled,
///             _ => Unhandled,
///         })
///     }
///
/// #     fn composite_event(
/// #         &mut self,
/// #         composite: Never,
/// #         _event: &Signal,
/// #         _context: &mut (),
/// #     ) -> Result<Outcome<Self>, Never> {
/// #         match composite {}
/// #     }
/// #
/// #     fn effect(&mut self, effect: Never, _context: &mut ()) -> Result<(), Never> {
/// #         match effect {}
/// #     }
/// #
/// #     fn choice(&mut self, choice: Never, _context: &mut ()) -> Result<Target<Self>, Never> {
/// #         match choice {}
/// #     }
/// }
///
/// let mut machine = Uninitialized::new(Printer).init(&mut ());
/// let mut stored: [Option<Signal>; 2] = [None, None];
/// let mut printed = 0;
///
/// // `Warming` defers the job. The caller stores the event.
/// if let Ok(Response::Deferred(event)) = machine.handle(Signal::Print, &mut ()) {
///     stored[0] = Some(event);
/// }
///
/// assert_eq!(machine.state(), Some(&Mode::Warming));
/// assert_eq!(stored, [Some(Signal::Print), None]);
///
/// // The response `Transitioned` is the signal to send the stored events again.
/// let mut transitioned = matches!(
///     machine.handle(Signal::Heated, &mut ()),
///     Ok(Response::Transitioned)
/// );
///
/// while transitioned {
///     transitioned = false;
///
///     for slot in &mut stored {
///         let Some(event) = slot.take() else {
///             continue;
///         };
///
///         // The printer never ends, so the call returns no failure.
///         match machine.handle(event, &mut ()) {
///             Ok(Response::Deferred(event)) => *slot = Some(event),
///             Ok(Response::Transitioned) => transitioned = true,
///             Ok(Response::Consumed) => printed += 1,
///             _ => {}
///         }
///     }
/// }
///
/// assert_eq!(machine.state(), Some(&Mode::Ready));
/// assert_eq!(stored, [None, None]);
/// assert_eq!(printed, 1);
/// ```
#[must_use = "a deferred event is lost if the caller ignores the response"]
pub enum Response<M: Machine> {
    /// An internal transition fired.
    ///
    /// The configuration did not change.
    Consumed,

    /// A transition fired, and the machine is in a stable configuration.
    ///
    /// The configuration can differ from the one before the call.
    ///
    /// A caller that stores deferred events sends them again after this
    /// response, and after the other results that the documentation of
    /// [`Response`] lists.
    Transitioned,

    /// No transition was enabled, and no state deferred the event.
    Discarded,

    /// A state deferred the event.
    ///
    /// The configuration did not change. The event returns to the caller by
    /// value. The machine keeps no copy of it and does not send it again.
    Deferred(M::Event),

    /// The step terminated the machine.
    ///
    /// The machine has no configuration afterwards, and it rejects each event
    /// until a reset. The termination of the machine tells how it ended.
    Terminated,
}

/// The way in which a root machine ended.
pub enum Termination<M: Machine> {
    /// The top region of the machine reached a final state.
    ///
    /// The machine ran no exit behavior.
    Completed,

    /// A transition went to an exit point of the machine.
    ///
    /// The machine ran every exit behavior before the effect of the
    /// transition.
    Exited(M::ExitPoint),

    /// A transition went to the terminate pseudostate.
    ///
    /// The machine ran the effect of the transition and no exit behavior. The
    /// exception is the continuation of a submachine state that maps an exit
    /// point of its child to the terminate pseudostate. The child and the
    /// submachine state exited before the effect.
    Terminated,
}

/// The reason why a machine did not accept an event.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub enum Rejection {
    /// The machine ended before the call.
    ///
    /// The termination of the machine tells how it ended. A reset puts the
    /// machine back to work.
    Terminated,

    /// The machine has no configuration and did not end.
    ///
    /// This is the case after a step that failed without recovery, after a
    /// step whose recovery failed, after an
    /// initial transition that failed or that ended at a vertex that the
    /// engine cannot enter, and after the caller dropped the future of an
    /// awaitable step.
    ///
    /// A reset puts the machine back to work.
    Poisoned,
}

impl<M: Machine> fmt::Debug for Response<M>
where
    M::Event: fmt::Debug,
{
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Consumed => formatter.write_str("Consumed"),
            Self::Transitioned => formatter.write_str("Transitioned"),
            Self::Discarded => formatter.write_str("Discarded"),
            Self::Deferred(event) => formatter.debug_tuple("Deferred").field(event).finish(),
            Self::Terminated => formatter.write_str("Terminated"),
        }
    }
}

impl<M: Machine> fmt::Debug for Termination<M>
where
    M::ExitPoint: fmt::Debug,
{
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Completed => formatter.write_str("Completed"),
            Self::Exited(exit_point) => formatter.debug_tuple("Exited").field(exit_point).finish(),
            Self::Terminated => formatter.write_str("Terminated"),
        }
    }
}

#[cfg(test)]
mod tests;
