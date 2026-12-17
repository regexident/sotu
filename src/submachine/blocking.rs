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
//! Each operation runs the functions of the engine of the child, on the data and
//! the history in the field that the parent lends, and on the configuration
//! that the parent lends. The child does not
//! know that it is a submachine, so a child that has its own submachine states
//! works in the same way, at any depth.
//!
//! A child that has exit points cannot be bound. The binding requires a child
//! whose [`Machine::ExitPoint`] is [`Never`], so no transition of the child can
//! leave through an exit point.

use crate::blocking::{Behavior, driver};
use crate::planner::completed as completed_leaf;
use crate::submachine::{DispatchFailure, Dispatched, EnterFailure, Entered, report};
use crate::{EventMap, Machine, Never, Submachine};

// uml[impl sm.core.submachine-state]
// uml[impl sm.sub.submachine-reference]
// uml[impl sm.sub.distinct-instantiation]
/// What a parent supplies for one of its submachine states.
///
/// The parent has one binding for each submachine state, also if two submachine
/// states have a child of the same type. A binding names the child and gives
/// the operations access to the parts of the submachine state that the parent
/// keeps: the field that holds the data and the history of the child, and the
/// context. It also holds the entry behavior and the exit behavior of the
/// submachine state itself, which run in the parent.
///
/// The error type of the parent must be a type that the error type of the child
/// converts into with [`From`]. The operations require this.
pub trait Binding<P: Behavior> {
    /// The machine of the submachine state.
    ///
    /// The child has no exit point, because an exit point needs a continuation
    /// of the parent.
    ///
    /// The child is a blocking machine. An awaitable machine does not satisfy
    /// the bound, so a blocking parent cannot name it.
    // sotu[impl submachine.modes]
    type Child: Behavior<ExitPoint = Never>;

    // sotu[impl submachine.events]
    /// The conversion of events between the parent and the child.
    ///
    /// Use [`Probe`](crate::Probe) to use the [`SubEvent`](crate::SubEvent)
    /// implementation of the child event type. A parent that knows both event
    /// types can name a map of its own.
    type Events: EventMap<P::Event, <Self::Child as Machine>::Event>;

    // sotu[impl submachine.field+2]
    /// Returns the field of the parent that holds the submachine.
    ///
    /// Each submachine state has its own field. The field lives as long as the
    /// parent. It holds the data of the child and the history of its composite
    /// states, so the child keeps both while its submachine state is not active.
    fn submachine(parent: &P) -> &Submachine<Self::Child>;

    /// Returns the field of the parent that holds the submachine, for a change.
    ///
    /// The function returns the field that [`Binding::submachine`] returns.
    fn submachine_mut(parent: &mut P) -> &mut Submachine<Self::Child>;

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
    /// `leaf` is the active leaf of the child.
    fn state(leaf: <Self::Child as Machine>::State) -> P::State;

    /// Returns the active leaf of the child that `state` holds.
    ///
    /// The operations call the function with the variant of the submachine
    /// state of this binding. A variant that holds no leaf, as the variant of a
    /// target can, answers `None`. A value of any other variant is a logic
    /// error that the function answers with `None`.
    fn leaf(state: P::State) -> Option<<Self::Child as Machine>::State>;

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
/// `leaf` is the active leaf of the parent. It holds the variant of the
/// submachine state. The function lends the configuration of the child to the
/// child and writes the variant back with the leaf that the child has after the
/// step. If the child has no leaf after a failure, `leaf` is `None`.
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
/// Panics in a debug build if `leaf` holds no leaf of the child. A child that
/// is active has a leaf. A release build returns [`Dispatched::Unhandled`].
pub fn dispatch<B, P>(
    parent: &mut P,
    leaf: &mut Option<P::State>,
    _history: &mut P::History,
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

    let mut child = leaf.take().and_then(B::leaf);
    let Submachine {
        machine, history, ..
    } = B::submachine_mut(parent);
    let stepped = driver::step(machine, &mut child, history, event, B::context(context));

    *leaf = child.map(B::state);

    report::dispatched::<P, B::Child>(stepped, embed::<B, P>)
}

// uml[impl sm.sub.entry-via-initial]
// uml[impl sm.sub.entry-via-entry-point]
// uml[impl sm.sub.entry-reference-target]
// uml[impl sm.sub.entry-point-kind]
// uml[impl sm.sub.connection-point-reference]
// uml[impl sm.sub.connection-point-matching]
// uml[impl sm.sub.entry-point-regions]
// uml[impl sm.entry.entry-point-effect-after-entry]
// uml[impl sm.entry.entry-point-behavior-sequence]
// uml[impl sm.entry.entry-point-default-entry]
// uml[impl sm.meta.reference-entry-point-kind]
/// Enters the child of a submachine state, by default or through an entry
/// point.
///
/// The function runs the entry behavior of the submachine state. It then runs
/// a compound transition of the child and raises the completion events of the
/// child, as the initial transition of a root machine does. The function
/// returns the variant of the submachine state that holds the active leaf of
/// the child.
///
/// If `entry_point` is `None`, the transition is the initial transition of the
/// child. If it is `Some`, the transition is the one that
/// [`Machine::entry_point`] returns for it, and the initial transition of the
/// child does not run. The transition starts in the top region of the child.
/// It runs the effect of its target, enters the composite states of the child
/// down to the target, and resolves the target. A composite state as target
/// enters by default. A choice or a history as target resolves inside the
/// child. A submachine state of the child as target enters its own child in the
/// same way, so entry points chain through each level.
///
/// A child in a final state of its top region is active. The parent then raises
/// the completion event of the submachine state. If the transition of the child
/// goes to the terminate pseudostate, the function returns
/// [`Entered::Terminated`].
///
/// The data of the field stays as it was, and the history of the child is the
/// history that earlier exits recorded.
///
/// # Errors
///
/// Returns [`EnterFailure::Execution`] if the entry behavior of the submachine
/// state or a behavior of the transition of the child fails. The child does not
/// recover from this failure, also if it has a recovery function. The failure
/// is a failure of the transition of the parent.
///
/// Returns [`EnterFailure::Completion`] if a completion function of the child
/// fails. The error is in the error type of the parent.
pub fn enter<B, P>(
    parent: &mut P,
    entry_point: Option<<B::Child as Machine>::EntryPoint>,
    _history: &mut P::History,
    context: &mut P::Context<'_, '_>,
) -> Result<Entered<P>, EnterFailure<P>>
where
    P: Behavior,
    B: Binding<P>,
    P::Error: From<<B::Child as Machine>::Error>,
{
    B::entry(parent, context).map_err(EnterFailure::Execution)?;

    let mut leaf = None;
    let Submachine {
        machine: child,
        history: child_history,
        ..
    } = B::submachine_mut(parent);
    let child_context = B::context(context);

    let result = driver::initialize(child, &mut leaf, child_history, entry_point, child_context)
        .and_then(|conclusion| {
            driver::settle(child, &mut leaf, child_history, conclusion, child_context)
        });

    report::entered::<P, B::Child>(result, leaf, B::state)
}

/// Exits the child of a submachine state.
///
/// The function exits the active states of the child, innermost first. It then
/// runs the exit behavior of the submachine state. The field keeps its data.
/// The composite states of the child that have history record the leaf that was
/// active.
///
/// `leaf` is the active leaf of the parent. It holds the variant of the
/// submachine state. The function removes it. A child without a leaf has no
/// state to exit.
///
/// # Errors
///
/// Returns the error of a behavior that fails, in the error type of the parent.
/// The child does not recover from this failure, also if it has a recovery
/// function. The failure is a failure of the transition of the parent.
pub fn exit<B, P>(
    parent: &mut P,
    leaf: &mut Option<P::State>,
    _history: &mut P::History,
    context: &mut P::Context<'_, '_>,
) -> Result<(), P::Error>
where
    P: Behavior,
    B: Binding<P>,
    P::Error: From<<B::Child as Machine>::Error>,
{
    let mut child = leaf.take().and_then(B::leaf);

    let Submachine {
        machine, history, ..
    } = B::submachine_mut(parent);

    driver::exit_all(machine, &mut child, history, B::context(context))?;

    B::exit(parent, context)
}

/// Returns `true` if the child is in a final state of its top region.
///
/// The completion event of a submachine state exists only while its child is in
/// such a final state.
pub fn completed<B, P>(leaf: &<B::Child as Machine>::State) -> bool
where
    P: Behavior,
    B: Binding<P>,
{
    completed_leaf::<B::Child>(leaf)
}
