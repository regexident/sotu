//! The operations of a blocking parent on a blocking child.
//!
//! A parent that implements [`Behavior`] has one binding type for each of its
//! submachine states. The binding implements [`Binding`], and it is a unit type
//! in most cases. The functions of [`Behavior`] for a submachine state each call
//! one operation of this module with the binding as a type argument. The
//! functions are `submachine_dispatch`, `submachine_enter`, `submachine_exit`
//! and `submachine_completed`, and the operations are [`dispatch`], [`enter`],
//! [`exit`] and [`completed`], in this order.
//!
//! Each operation runs the functions of the engine of the child, on the field,
//! the configuration and the history that the parent lends. The child does not
//! know that it is a submachine, so a child that has its own submachine states
//! works in the same way, at any depth.
//!
//! A child that has exit points cannot be bound. The binding requires a child
//! whose [`Machine::ExitPoint`] is [`Never`], so no transition of the child can
//! leave through an exit point.

use crate::blocking::{Behavior, driver};
use crate::planner::{
    Conclusion, Interruption, Recovery, StepFailure, Stepped, completed as completed_leaf,
};
use crate::submachine::{DispatchFailure, Dispatched, EnterFailure, Entered};
use crate::{EventMap, Machine, Never};

// uml[impl sm.core.submachine-state]
// uml[impl sm.sub.submachine-reference]
// uml[impl sm.sub.distinct-instantiation]
/// What a parent supplies for one of its submachine states.
///
/// The parent has one binding for each submachine state, also if two submachine
/// states have a child of the same type. A binding names the child and gives
/// the operations access to the three parts of the submachine state that the
/// parent keeps: the field with the data of the child, the history of the child
/// in the history store of the parent, and the context. It also holds the entry
/// behavior and the exit behavior of the submachine state itself, which run in
/// the parent.
///
/// The error type of the parent must be a type that the error type of the child
/// converts into with [`From`]. The operations require this.
pub trait Binding<P: Behavior> {
    /// The machine of the submachine state.
    ///
    /// The child has no exit point, because an exit point needs a continuation
    /// of the parent.
    type Child: Behavior<ExitPoint = Never>;

    // sotu[impl submachine.events]
    /// The conversion of events between the parent and the child.
    ///
    /// Use [`Probe`](crate::Probe) to use the [`SubEvent`](crate::SubEvent)
    /// implementation of the child event type. A parent that knows both event
    /// types can name a map of its own.
    type Events: EventMap<P::Event, <Self::Child as Machine>::Event>;

    // sotu[impl submachine.field]
    /// Returns the field of the parent that holds the data of the child.
    ///
    /// Each submachine state has its own field. The field lives as long as the
    /// parent, so it keeps its data while the child is not active.
    fn machine(parent: &mut P) -> &mut Self::Child;

    /// Returns the part of the history store of the parent that belongs to the
    /// child.
    fn history(history: &mut P::History) -> &mut <Self::Child as Machine>::History;

    // sotu[related submachine.context]
    /// Returns the context that the child receives for one operation.
    ///
    /// The child receives the context of the parent, so the context types of
    /// the two machines are the same type.
    fn context<'a, 'ctx, 'data: 'ctx>(
        context: &'a mut P::Context<'ctx, 'data>,
    ) -> &'a mut <Self::Child as Machine>::Context<'ctx, 'data>;

    /// Returns the variant of the submachine state that holds `leaf`.
    ///
    /// `leaf` is the active leaf of the child. A variant that is the target of
    /// a transition holds `None`.
    fn state(leaf: Option<<Self::Child as Machine>::State>) -> P::State;

    /// Runs the entry behavior of the submachine state.
    ///
    /// The operation [`enter`] calls this function before it enters the child.
    /// The default entry behavior does nothing.
    fn entry(_parent: &mut P, _context: &mut P::Context<'_, '_>) -> Result<(), P::Error> {
        Ok(())
    }

    /// Runs the exit behavior of the submachine state.
    ///
    /// The operation [`exit`] calls this function after it exited the child.
    /// The default exit behavior does nothing.
    fn exit(_parent: &mut P, _context: &mut P::Context<'_, '_>) -> Result<(), P::Error> {
        Ok(())
    }
}

/// Turns the event of the parent into an event of the child, or gives it back.
fn project<B, P>(event: P::Event) -> Result<<B::Child as Machine>::Event, P::Event>
where
    P: Behavior,
    B: Binding<P>,
{
    <B::Events as EventMap<P::Event, <B::Child as Machine>::Event>>::project(event)
}

/// Turns an event of the child into an event of the parent.
fn embed<B, P>(event: <B::Child as Machine>::Event) -> P::Event
where
    P: Behavior,
    B: Binding<P>,
{
    <B::Events as EventMap<P::Event, <B::Child as Machine>::Event>>::embed(event)
}

// uml[impl sm.evt.priority-partial-order]
// uml[impl sm.evt.priority-by-source-state]
// uml[impl sm.evt.priority-comparison]
// sotu[impl error.submachine]
/// Offers `event` to the child of a submachine state.
///
/// The event map turns `event` into an event of the child. If the map does not
/// turn it, the function returns [`Dispatched::Unhandled`] with `event`. The
/// child then selects a transition with its own states, innermost first, as
/// any machine does. A state of the child has a higher priority than the
/// submachine state, and the submachine state has a higher priority than each
/// composite state that contains it in the parent.
///
/// - If the child handles the event, or defers it, the function returns
///   [`Dispatched::Consumed`] or [`Dispatched::Deferred`].
/// - If no state of the child answers, the function returns
///   [`Dispatched::Unhandled`] with the event, mapped back to the event of the
///   parent. A child in a final state of its top region answers no event.
/// - If a state of the child answers with a transition, the child runs it, and
///   the completion events that it causes. The function returns
///   [`Dispatched::Transitioned`], or [`Dispatched::Completed`] if the child
///   reached a final state of its top region, or [`Dispatched::Terminated`] if
///   the transition went to the terminate pseudostate.
///
/// `leaf` is the configuration of the child in the variant of the submachine
/// state.
///
/// # Errors
///
/// Returns [`DispatchFailure::Selection`] with the error and the mapped event
/// if a handler of the child fails. Nothing changes in the child.
///
/// Returns [`DispatchFailure::Completion`] if a completion function of the child
/// fails.
///
/// If a behavior fails in the transition that the child selected, the child
/// applies its own [`Behavior::recovery`]. The function returns
/// [`DispatchFailure::Recovered`] if the child entered its recovery target,
/// [`DispatchFailure::Terminated`] if the recovery target is the terminate
/// pseudostate, and [`DispatchFailure::Execution`] in each other case. The
/// parent applies its own recovery after the last one. Errors are in the
/// error type of the parent.
///
/// # Panics
///
/// Panics in a debug build if `leaf` is `None`. A child that is active has a
/// leaf. A release build returns [`Dispatched::Unhandled`].
pub fn dispatch<B, P>(
    parent: &mut P,
    leaf: &mut Option<<B::Child as Machine>::State>,
    history: &mut P::History,
    event: P::Event,
    context: &mut P::Context<'_, '_>,
) -> Result<Dispatched<P>, DispatchFailure<P>>
where
    P: Behavior,
    B: Binding<P>,
    P::Error: From<<B::Child as Machine>::Error>,
{
    let event = match project::<B, P>(event) {
        Ok(event) => event,
        Err(event) => return Ok(Dispatched::Unhandled(event)),
    };

    let stepped = driver::step(
        B::machine(parent),
        leaf,
        B::history(history),
        event,
        B::context(context),
    );

    match stepped {
        Ok(Stepped::Discarded(event)) => Ok(Dispatched::Unhandled(embed::<B, P>(event))),
        Ok(Stepped::Consumed) => Ok(Dispatched::Consumed),
        Ok(Stepped::Deferred(event)) => Ok(Dispatched::Deferred(embed::<B, P>(event))),
        Ok(Stepped::Concluded(conclusion)) => match conclusion {
            Conclusion::Settled => Ok(Dispatched::Transitioned),
            Conclusion::Completed => Ok(Dispatched::Completed),
            Conclusion::Terminated => Ok(Dispatched::Terminated),
            Conclusion::Exited(exit_point) => match exit_point {},
        },
        Err(StepFailure::Selection(failure)) => Err(DispatchFailure::Selection {
            error: failure.error.into(),
            event: embed::<B, P>(failure.event),
        }),
        Err(StepFailure::Completion(error)) => Err(DispatchFailure::Completion(error.into())),
        Err(StepFailure::Execution(recovery)) => Err(match recovery {
            Recovery::Recovered(error) => DispatchFailure::Recovered(error.into()),
            Recovery::Poisoned(error) => DispatchFailure::Execution(error.into()),
            Recovery::Ended(error, Conclusion::Terminated) => {
                DispatchFailure::Terminated(error.into())
            }
            // The recovery target is a final state of the top region of the
            // child, so the child is active in it and completes the submachine
            // state. The parent raises the completion event.
            Recovery::Ended(error, Conclusion::Completed | Conclusion::Settled) => {
                DispatchFailure::Recovered(error.into())
            }
            Recovery::Ended(_, Conclusion::Exited(exit_point)) => match exit_point {},
        }),
    }
}

// uml[impl sm.sub.entry-via-initial]
/// Enters the child of a submachine state by default.
///
/// The function runs the entry behavior of the submachine state. It then runs
/// the initial compound transition of the child and raises the completion
/// events of the child, as the initial transition of a root machine does. The
/// function returns the variant of the submachine state that holds the active
/// leaf of the child.
///
/// A child in a final state of its top region is active. The parent then raises
/// the completion event of the submachine state. If the initial transition of
/// the child goes to the terminate pseudostate, the function returns
/// [`Entered::Terminated`].
///
/// The child enters by default each time. The data of the field stays as it
/// was, and the history of the child is the history that earlier exits
/// recorded.
///
/// # Errors
///
/// Returns [`EnterFailure::Execution`] if the entry behavior of the submachine
/// state or a behavior of the initial transition fails. The child does not
/// recover from this failure, also if it has a recovery function. The failure
/// is a failure of the transition of the parent.
///
/// Returns [`EnterFailure::Completion`] if a completion function of the child
/// fails. The error is in the error type of the parent.
pub fn enter<B, P>(
    parent: &mut P,
    history: &mut P::History,
    context: &mut P::Context<'_, '_>,
) -> Result<Entered<P>, EnterFailure<P>>
where
    P: Behavior,
    B: Binding<P>,
    P::Error: From<<B::Child as Machine>::Error>,
{
    B::entry(parent, context).map_err(EnterFailure::Execution)?;

    let mut leaf = None;
    let child = B::machine(parent);
    let child_history = B::history(history);
    let child_context = B::context(context);

    let result =
        driver::initialize(child, &mut leaf, child_history, child_context).and_then(|conclusion| {
            driver::settle(child, &mut leaf, child_history, conclusion, child_context)
        });

    match result {
        Ok(Conclusion::Settled | Conclusion::Completed) => Ok(Entered::State(B::state(leaf))),
        Ok(Conclusion::Terminated) => Ok(Entered::Terminated),
        Ok(Conclusion::Exited(exit_point)) => match exit_point {},
        Err(Interruption::Completion(error)) => Err(EnterFailure::Completion {
            state: B::state(leaf),
            error: error.into(),
        }),
        Err(Interruption::Execution(error)) => Err(EnterFailure::Execution(error.into())),
    }
}

/// Exits the child of a submachine state.
///
/// The function exits the active states of the child, innermost first. It then
/// runs the exit behavior of the submachine state. The field keeps its data.
/// The composite states of the child that have history record the leaf that was
/// active.
///
/// `leaf` is the configuration of the child in the variant of the submachine
/// state. The function removes it. A child without a leaf has no state to exit.
///
/// # Errors
///
/// Returns the error of a behavior that fails, in the error type of the parent.
/// The child does not recover from this failure, also if it has a recovery
/// function. The failure is a failure of the transition of the parent.
pub fn exit<B, P>(
    parent: &mut P,
    leaf: &mut Option<<B::Child as Machine>::State>,
    history: &mut P::History,
    context: &mut P::Context<'_, '_>,
) -> Result<(), P::Error>
where
    P: Behavior,
    B: Binding<P>,
    P::Error: From<<B::Child as Machine>::Error>,
{
    driver::exit_all(
        B::machine(parent),
        leaf,
        B::history(history),
        B::context(context),
    )?;

    B::exit(parent, context)
}

/// Returns `true` if the child is in a final state of its top region.
///
/// The completion event of a submachine state exists only while its child is in
/// such a final state.
pub fn completed<B, P>(leaf: &Option<<B::Child as Machine>::State>) -> bool
where
    P: Behavior,
    B: Binding<P>,
{
    completed_leaf::<B::Child>(leaf)
}
