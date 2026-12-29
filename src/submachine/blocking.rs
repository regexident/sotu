//! The operations of a blocking parent on a blocking child.
//!
//! A parent that implements [`Behavior`] has one binding type for each of its
//! submachine states. The binding implements [`Binding`], and it is a unit type
//! in most cases. The functions of [`Behavior`] for a submachine state each call
//! one operation of this module with the binding as a type argument. The
//! functions are `submachine_dispatch`, `submachine_enter`, `submachine_exit`
//! and `submachine_completed`, and the operations are [`dispatch`], [`enter`],
//! [`exit`] and [`completed`], in this order. The function `submachine_enter`
//! also calls [`restore`], for a deep history restore of the parent.
//!
//! Each operation runs the functions of the engine of the child, on the data,
//! the configuration and the history in the field that the parent lends. The
//! child does not know that it is a submachine, so a child that has its own
//! submachine states works in the same way, at any depth.
//!
//! A child that has exit points needs a continuation in the binding. The
//! function [`Binding::exit_point`] receives the exit point that a transition of
//! the child reached and returns the target of the parent that continues it.

use crate::blocking::{Behavior, driver};
use crate::planner::{Conclusion, Stepped, completed as completed_leaf};
use crate::submachine::{
    DispatchFailure, Dispatched, EnterFailure, Entered, Start, child_resumption, report,
};
use crate::{EventMap, Machine, StateKind, StateNode, Submachine, Target};

// uml[impl sm.core.submachine-state]
// uml[impl sm.sub.submachine-reference]
// uml[impl sm.sub.distinct-instantiation]
/// What a parent supplies for one of its submachine states.
///
/// The parent has one binding for each submachine state, also if two submachine
/// states have a child of the same type. A binding names the child and gives
/// the operations access to the parts of the submachine state that the parent
/// keeps: the field that holds the data, the configuration and the history of
/// the child, and the context. It also holds the entry behavior and the exit
/// behavior of the submachine state itself, which run in the parent.
///
/// The error type of the parent must be a type that the error type of the child
/// converts into with [`From`]. The operations require this.
pub trait Binding<P: Behavior> {
    /// The machine of the submachine state.
    ///
    /// The child is a blocking machine. An awaitable machine does not satisfy
    /// the bound, so a blocking parent cannot name it.
    // sotu[impl submachine.modes]
    type Child: Behavior;

    // sotu[impl submachine.events]
    /// The conversion of events between the parent and the child.
    ///
    /// Use [`Probe`](crate::Probe) to use the [`SubEvent`](crate::SubEvent)
    /// implementation of the child event type. A parent that knows both event
    /// types can name a map of its own.
    type Events: EventMap<P::Event, <Self::Child as Machine>::Event>;

    // sotu[impl submachine.field+2]
    // sotu[impl submachine.encapsulation]
    /// Returns the field of the parent that holds the submachine.
    ///
    /// Each submachine state has its own field. The field lives as long as the
    /// parent. It holds the data of the child, its configuration and the
    /// history of its composite states. The child keeps the data and the
    /// history while its submachine state is not active.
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

    // sotu[impl submachine.continuation]
    // uml[impl sm.entry.encapsulated-states]
    // uml[impl sm.meta.reference-exit-point-kind]
    // uml[impl sm.meta.submachine-connection-matching]
    /// Returns the target of the parent that continues a transition of the child
    /// to `exit_point`.
    ///
    /// The function maps each exit point of the child to one target of the
    /// parent, as [`Machine::entry_point`] maps each entry point of a machine. It
    /// reads no state, so it has no receiver, no context and no event, and it
    /// cannot fail. The transition from the submachine state to the target is
    /// external. The target can be a choice of the parent. The choice then runs
    /// after the child and the submachine state exited, and it decides the
    /// target from the data of the parent.
    ///
    /// The operation [`dispatch`] calls this function when a transition of the
    /// child goes to an exit point.
    ///
    /// The default function is for a child without exit points, which the
    /// operation never calls it for. A debug build asserts if the operation
    /// calls it. A release build returns [`Target::terminate`].
    fn exit_point(_exit_point: <Self::Child as Machine>::ExitPoint) -> Target<P> {
        debug_assert!(
            false,
            "a submachine state whose child has exit points needs the function `exit_point`"
        );

        Target::terminate()
    }

    /// Runs the entry behavior of the submachine state.
    ///
    /// The operations [`enter`] and [`restore`] call this function before they
    /// enter the child. The default entry behavior does nothing.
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
// uml[impl sm.sub.exit-reference-source]
// uml[impl sm.sub.exit-point-kind]
// uml[impl sm.sub.exit-point-inverse]
// uml[impl sm.sub.connection-point-reference]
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
/// - If the transition goes to an exit point of the child, a handler, a choice
///   or a completion function selected it. The child runs its transition to the
///   end, as a root machine does: it exits its states innermost first and runs
///   the effect. The function then maps the exit point with
///   [`Binding::exit_point`] and returns [`Dispatched::Exited`] with the target.
///   The parent runs the rest of the compound transition, as the step of the
///   parent says.
///
/// The child runs on the configuration in its field. The leaf of the parent
/// stays in place. A field without a configuration gives the event back as
/// [`Dispatched::Unhandled`], so that the handler of the submachine state
/// receives it. Before the function reports [`Dispatched::Terminated`],
/// [`DispatchFailure::Execution`] or [`DispatchFailure::Terminated`], it
/// discards what the child left, so that the field has no configuration.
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
pub fn dispatch<B, P>(
    parent: &mut P,
    event: P::Event,
    context: &mut P::Context<'_, '_>,
) -> Result<Dispatched<P>, DispatchFailure<P>>
where
    P: Behavior,
    B: Binding<P>,
    P::Error: From<<B::Child as Machine>::Error>,
{
    // A resumed submachine state whose field was not resumed has no child to
    // offer the event to.
    if B::submachine(parent).state().is_none() {
        return Ok(Dispatched::Unhandled(event));
    }

    let event = match project::<B, P>(event) {
        Ok(event) => event,
        Err(event) => return Ok(Dispatched::Unhandled(event)),
    };

    let Submachine {
        machine,
        leaf,
        history,
        ..
    } = B::submachine_mut(parent);
    let stepped = driver::step(machine, leaf, history, event, B::context(context));

    // The child ran the whole transition, so it has no configuration. The
    // continuation maps the exit point, and the parent runs the rest.
    if let Ok(Stepped::Concluded(Conclusion::Exited(exit_point))) = stepped {
        return Ok(Dispatched::Exited {
            target: B::exit_point(exit_point),
        });
    }

    let reported = report::dispatched::<P, B::Child>(stepped, embed::<B, P>);

    // A child that ended or failed without a recovery keeps no configuration,
    // and no behavior runs for what it leaves.
    if matches!(
        reported,
        Ok(Dispatched::Terminated)
            | Err(DispatchFailure::Execution(_) | DispatchFailure::Terminated(_))
    ) {
        B::submachine_mut(parent).discard();
    }

    reported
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
/// child, as the initial transition of a root machine does. The child keeps
/// its leaf in the field. The function returns `state`, which is the variant of
/// the submachine state.
///
/// If the field still holds a configuration or a record, the function discards
/// it before it enters the child.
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
/// A transition of the child, or a completion transition that follows it, can go
/// to an exit point of the child. The child then runs that transition to its
/// end. The function maps the exit point with [`Binding::exit_point`] and
/// returns [`Entered::Exited`] with `state` and the target. The field then holds
/// no configuration.
///
/// The data of the field stays as it was, and the history of the child is the
/// history that earlier exits recorded.
///
/// The caller must pass the variant of `state` for the submachine state of this
/// binding. The check does not distinguish two submachine states. A
/// `state` that is not a submachine state is a logic error. A release build
/// does not check it, and the function makes `state` the leaf as it is.
///
/// # Panics
///
/// Panics in a debug build if `state` is not a submachine state.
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
    state: P::State,
    entry_point: Option<<B::Child as Machine>::EntryPoint>,
    context: &mut P::Context<'_, '_>,
) -> Result<Entered<P>, EnterFailure<P>>
where
    P: Behavior,
    B: Binding<P>,
    P::Error: From<<B::Child as Machine>::Error>,
{
    enter_child::<B, P>(parent, state, Start::Initial(entry_point), context)
}

// sotu[impl submachine.record]
// uml[impl sm.entry.deep-history-entry]
/// Restores the child of a submachine state from its record.
///
/// The function runs the entry behavior of the submachine state. It then
/// enters the child at its record, in the same way as a deep history restore of
/// a composite state: it enters the composite states of the child that contain
/// the recorded leaf, outermost first, and then the leaf, with its data. It
/// runs no initial transition of a restored level and no effect. A recorded
/// submachine state restores its own child in the same way. The function
/// removes the record.
///
/// A final state is not restored. If the record is a final state in the top
/// region of the child, or if the field holds no record, the child enters by
/// default. If the record is a final state in a composite state, that composite
/// state enters by default.
///
/// The results are the results of [`enter`].
///
/// # Panics
///
/// Panics in a debug build if `state` is not a submachine state.
///
/// # Errors
///
/// Returns the errors of [`enter`].
pub fn restore<B, P>(
    parent: &mut P,
    state: P::State,
    context: &mut P::Context<'_, '_>,
) -> Result<Entered<P>, EnterFailure<P>>
where
    P: Behavior,
    B: Binding<P>,
    P::Error: From<<B::Child as Machine>::Error>,
{
    enter_child::<B, P>(parent, state, Start::Record, context)
}

/// Runs the entry behavior of the submachine state and then the transition of
/// the child that `start` names.
fn enter_child<B, P>(
    parent: &mut P,
    state: P::State,
    start: Start<B::Child>,
    context: &mut P::Context<'_, '_>,
) -> Result<Entered<P>, EnterFailure<P>>
where
    P: Behavior,
    B: Binding<P>,
    P::Error: From<<B::Child as Machine>::Error>,
{
    debug_assert!(
        state.kind() == StateKind::Submachine,
        "the operation `{}` needs the state of its submachine state",
        start.operation()
    );

    if let Err(error) = B::entry(parent, context) {
        B::submachine_mut(parent).discard();

        return Err(EnterFailure::Execution(error));
    }

    // The field can hold a configuration that no entry made, for example after
    // a resume. `child_resumption` removes it.
    let field = B::submachine_mut(parent);
    let resumption = child_resumption(field, start);
    let Submachine {
        machine: child,
        leaf,
        history: child_history,
        ..
    } = field;
    let child_context = B::context(context);

    let result = driver::enter_resumption(child, leaf, child_history, resumption, child_context)
        .and_then(|conclusion| {
            driver::settle(child, leaf, child_history, conclusion, child_context)
        });
    let entered = report::entered::<P, B::Child>(result, leaf.is_some(), state, B::exit_point);

    // A child that did not settle keeps no configuration.
    if matches!(
        entered,
        Ok(Entered::Terminated) | Err(EnterFailure::Execution(_))
    ) {
        B::submachine_mut(parent).discard();
    }

    entered
}

// uml[impl sm.sub.submachine-exit]
// uml[impl sm.entry.exit-point-exit-behavior]
// sotu[impl submachine.record]
/// Exits the child of a submachine state.
///
/// The function exits the active states of the child, innermost first. It then
/// runs the exit behavior of the submachine state. The field keeps its data. The
/// composite states of the child that have history record the leaf that was
/// active. The field keeps this leaf, with its state-local data, as the record
/// that [`restore`] reads.
///
/// A child that left through an exit point has no configuration. The function
/// then exits nothing in the child and runs the exit behavior of the submachine
/// state only. It does the same for a field that holds a record already, and the
/// field keeps the record.
///
/// # Errors
///
/// Returns the error of a behavior that fails, in the error type of the parent.
/// The child does not recover from this failure, also if it has a recovery
/// function. The failure is a failure of the transition of the parent.
pub fn exit<B, P>(parent: &mut P, context: &mut P::Context<'_, '_>) -> Result<(), P::Error>
where
    P: Behavior,
    B: Binding<P>,
    P::Error: From<<B::Child as Machine>::Error>,
{
    let field = B::submachine_mut(parent);

    // A record is a leaf that is not active, so the child has nothing to exit.
    if !field.is_recorded() {
        match driver::exit_all(
            &mut field.machine,
            &mut field.leaf,
            &mut field.history,
            B::context(context),
        ) {
            Ok(exited) => field.record(exited),
            Err(error) => {
                // A child that fails to exit does not stay in the field, so
                // that its state-local data drops before the parent recovers.
                field.discard();

                return Err(error.into());
            }
        }
    }

    B::exit(parent, context)
}

/// Returns `true` if the child is in a final state of its top region.
///
/// The completion event of a submachine state exists only while its child is in
/// such a final state.
pub fn completed<B, P>(parent: &P) -> bool
where
    P: Behavior,
    B: Binding<P>,
{
    B::submachine(parent)
        .state()
        .is_some_and(completed_leaf::<B::Child>)
}
