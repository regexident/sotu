//! The operations that run a submachine state for its parent.
//!
//! A submachine state is a leaf of its parent machine. It refers to another
//! machine, the child, which has its own states, history and effect function.
//! The child is a machine in its own right and never sees its parent. The
//! parent reaches the child only through five operations. With them, the parent:
//!
//! - offers an event to the child
//! - enters the child
//! - restores the child
//! - exits the child
//! - asks whether the child is in a final state of its top region
//!
//! Each operation is a function that takes a binding type. The binding names
//! the child and the other things that the parent supplies. The module
//! [`blocking`] has the operations and the binding trait for a parent and a
//! child that do not suspend. The module [`awaitable`] has them for a parent
//! that can suspend.
//!
//! The types of this module are the results of the operations. They do not
//! depend on the way that a machine runs.
//!
//! # Storage
//!
//! The parent keeps these parts of a submachine state, and the child keeps
//! nothing outside of them:
//!
//! - The data, the configuration and the history of the child are in a field
//!   of the parent. The field has the type [`Submachine`]. It lives as long as
//!   the parent, so it keeps the data while the child is not active. It keeps
//!   the history until the run of the root machine ends. The configuration
//!   exists while the submachine state is active.
//! - The field can also hold a record, which is the leaf that the child had
//!   when it stopped being active through an exit: the parent exited the
//!   submachine state, or a transition of the child went to an exit point. The
//!   record has the storage of the leaf of the configuration. A deep history
//!   restore of the parent enters the child at the record with the operation
//!   `restore`, which moves it into the configuration. Each other entry of the
//!   submachine state, a discard and a reset drop it. The record is therefore
//!   lost if the entry behavior of the submachine state fails, also when a deep
//!   history restores the state. It is also lost if a behavior of the child
//!   fails during the restore, or if the parent later abandons the restored
//!   child without an exit.
//! - The variant of the submachine state in the type `State` of the parent is a
//!   unit variant. The parent reads the configuration of the child from the
//!   field, with [`Submachine::state`].
//!
//! Two submachine states of one parent have separate fields, also if their
//! children have the same type. The history store of the parent holds the
//! history of the composite states of the parent only.
//!
//! A parent that resumes in a submachine state gives the field its
//! configuration with [`Submachine::resume`]. A resumed parent whose field has
//! no configuration is a logic error. The child then handles no event, and the
//! handler of the submachine state receives each event.
//!
//! # Events, errors and context
//!
//! An event crosses the boundary of a submachine state through an
//! [`EventMap`](crate::EventMap). The map either turns an event of the parent
//! into an event of the child, or it gives the event back to the parent
//! unchanged. A child that does not handle an event gives the event back, and
//! the map turns it into an event of the parent again. The parent then offers
//! it to the handler of the submachine state and to its composite states.
//!
//! The error type of the parent is a type that the error type of the child
//! converts into with [`From`]. The operations convert the errors of the child
//! at the boundary, at every level of nesting.
//!
//! The function `Binding::context` of the binding gives the child its context
//! for each operation. It returns the context of the parent, or a context that
//! it borrows from the context of the parent. A generated binding names the map
//! and the function with the keys `events` and `context` of the attribute
//! `submachine_state`. Without the keys, the map is [`Probe`](crate::Probe) and
//! the child receives the context of the parent.
//!
//! # Exit points
//!
//! A transition of the child can go to an exit point of the child. The child
//! runs this transition to its end with its ordinary step: it exits its active
//! states, innermost first, and runs the effect. The child then has no
//! configuration, and its field holds the exited leaf as the record. The
//! binding of the submachine state supplies a continuation. The continuation is
//! a function that maps the exit point to a target of the parent. It reads no
//! state and cannot fail, in the same way as [`Machine::entry_point`]. A parent
//! that needs a decision at run time maps the exit point to a choice. The parent
//! runs the choice after the child and the submachine state exited.
//!
//! The parent then runs an ordinary external transition from the submachine
//! state to the target. The transition records history, runs the exit behavior
//! of the submachine state, exits each composite state of the parent up to the
//! boundary of the transition, runs the effect of the target, and enters the
//! target. If the target is an exit point of the parent, the parent reports it
//! to its own parent in the same way. A root machine ends with
//! [`Termination::Exited`](crate::Termination::Exited).
//!
//! The child can also reach an exit point while the parent enters it: by
//! default, through an entry point or at its record. The entry behavior of the
//! submachine state ran then, and the parent runs the same external transition.
//! The operation returns [`Entered::Exited`] for this.
//!
//! # The terminate pseudostate
//!
//! If the continuation maps an exit point to [`Target::terminate`], the child
//! and the submachine state exit, and the effect of the continuation runs. The
//! root machine then ends with
//! [`Termination::Terminated`](crate::Termination::Terminated). No composite
//! state of the parent and no state of an outer machine runs an exit behavior,
//! and the parent records no history.
//!
//! A transition of the child directly to the terminate pseudostate is
//! different. It runs its effect and no exit behavior at any level.
//!
//! # Calls of `discard` and `reset`
//!
//! A machine drops its leaf without exit behaviors in a recovery and at the end
//! of a run of the root machine. If the leaf is an active submachine state, the
//! machine first calls [`Machine::discard_submachine`], which calls
//! [`Submachine::discard`] on the field. A discard drops the configuration or
//! the record of the child and runs no behavior. It drops the data of the
//! active leaves innermost first, and it keeps the history of the child.
//!
//! A transition can exit a submachine state and still hold it. If the run goes
//! on, this leaf drops without the call when the transition enters its next
//! leaf, or when a behavior fails, so the record of the child stays. At the end
//! of a run, the machine calls `discard_submachine` for an active submachine
//! state and for one that it still holds, so the record of the child drops.
//!
//! The end of a run, and the start of `init`, also call
//! [`Machine::reset_submachines`], which resets each submachine field with
//! [`Submachine::reset`]. This drops the configuration, the record and the
//! history of each child, also if its submachine state is not active, and it
//! resets the fields of the child in turn. It drops the data of the leaves of
//! a chain of active children innermost first, as a discard does. The macro
//! generates both functions. A hand-written parent writes them, and the engine
//! cannot detect that `reset_submachines` is missing.
//!
//! The end of a run drops the leaf of the root machine first, then its history,
//! and then the remaining values of each field. The section "End of a run" of
//! the [blocking module](crate::blocking) gives the full order.
//!
//! # Examples
//!
//! A plant has a valve in its submachine state `running`. The valve leaves
//! through the exit point `Closed`, and the continuation of the plant maps this
//! exit point to the state `idle`:
//!
//! ```
//! # #[cfg(feature = "macros")]
//! # fn main() {
//! use sotu::prelude::*;
//! use sotu::{Submachine, submachine_state};
//!
//! // The macro generates the type `State` in the module of the machine, so the
//! // child has a module of its own.
//! mod valve {
//!     use sotu::prelude::*;
//!
//!     pub struct Turn;
//!
//!     #[derive(Event)]
//!     pub enum Knob {
//!         Turn(Turn),
//!     }
//!
//!     pub enum Exit {
//!         Closed,
//!     }
//!
//!     #[derive(Default)]
//!     pub struct Valve;
//!
//!     #[state_machine(initial = State::Shut, exit_point = Exit, derive(Debug, PartialEq))]
//!     impl Valve {
//!         #[state]
//!         fn shut(event: &Knob) -> Outcome<Self> {
//!             match event {
//!                 Knob::Turn(_) => Transition(State::Open.into()),
//!             }
//!         }
//!
//!         #[state]
//!         fn open(event: &Knob) -> Outcome<Self> {
//!             match event {
//!                 Knob::Turn(_) => Transition(Target::exit(Exit::Closed)),
//!             }
//!         }
//!     }
//! }
//!
//! pub struct Start;
//!
//! #[derive(Event)]
//! pub enum Signal {
//!     Start(Start),
//!     Turn(valve::Turn),
//! }
//!
//! // The field `valve` holds the data, the configuration and the history of the
//! // child. The variant `State::Running` is a unit variant.
//! pub struct Plant {
//!     valve: Submachine<valve::Valve>,
//! }
//!
//! #[state_machine(initial = State::Idle, derive(Debug, PartialEq))]
//! impl Plant {
//!     #[state]
//!     fn idle(event: &Signal) -> Outcome<Self> {
//!         match event {
//!             Signal::Start(_) => Transition(State::running()),
//!             Signal::Turn(_) => Unhandled,
//!         }
//!     }
//!
//!     #[submachine_state(machine = valve::Valve, field = valve, exit_point = after_valve)]
//!     fn running() -> Outcome<Self> {
//!         Unhandled
//!     }
//!
//!     // The continuation takes the exit point and returns a target of the
//!     // parent. It has no receiver and no context, and it cannot fail.
//!     fn after_valve(exit_point: valve::Exit) -> Target<Self> {
//!         match exit_point {
//!             valve::Exit::Closed => State::Idle.into(),
//!         }
//!     }
//! }
//!
//! let valve = Submachine::new(valve::Valve);
//! let mut plant = Plant { valve }.state_machine().init(&mut ());
//!
//! assert_eq!(plant.valve.state(), None);
//!
//! assert!(matches!(
//!     plant.handle(Signal::Start(Start), &mut ()),
//!     Ok(Response::Transitioned)
//! ));
//! assert_eq!(plant.state(), Some(&State::Running));
//! assert_eq!(plant.valve.state(), Some(&valve::State::Shut));
//!
//! assert!(matches!(
//!     plant.handle(Signal::Turn(valve::Turn), &mut ()),
//!     Ok(Response::Transitioned)
//! ));
//! assert_eq!(plant.valve.state(), Some(&valve::State::Open));
//!
//! // The valve leaves through its exit point. The plant continues in `Idle`,
//! // and the valve has no configuration.
//! assert!(matches!(
//!     plant.handle(Signal::Turn(valve::Turn), &mut ()),
//!     Ok(Response::Transitioned)
//! ));
//! assert_eq!(plant.state(), Some(&State::Idle));
//! assert_eq!(plant.valve.state(), None);
//! # }
//! # #[cfg(not(feature = "macros"))]
//! # fn main() {}
//! ```
//!
//! # Modes
//!
//! A machine is a blocking machine or an awaitable machine, and it implements
//! one of [`blocking::Behavior`](crate::blocking::Behavior) and
//! [`awaitable::Behavior`](crate::awaitable::Behavior), not both. The mode of a
//! child is the trait that the child implements.
//!
//! - A blocking parent has a blocking child. The module [`blocking`] has its
//!   operations.
//! - An awaitable parent has a blocking child or an awaitable child. The module
//!   [`awaitable`] has its operations. The operations run the functions of a
//!   blocking child in place, and they await the functions of an awaitable
//!   child. The operation finds the mode of the child from the child, so the
//!   parent does not name it.
//!
//! A blocking parent cannot have an awaitable child, because a blocking child is
//! the only one that a blocking binding accepts. The compiler rejects a binding
//! of a blocking parent that names an awaitable child with an unsatisfied
//! bound:
//!
//! ```compile_fail,E0277
//! use core::marker::PhantomData;
//!
//! use sotu::submachine::blocking::Binding;
//! use sotu::{EventMap, Never, Submachine, awaitable, blocking};
//!
//! struct Map;
//!
//! impl<P, C> EventMap<P, C> for Map {
//! #   fn project(event: P) -> Result<C, P> {
//! #       Err(event)
//! #   }
//! #
//! #   fn embed(_event: C) -> P {
//! #       loop {}
//! #   }
//! }
//!
//! struct Dock<P, C>(PhantomData<(P, C)>);
//!
//! // The parent is blocking, and the child is awaitable.
//! impl<P, C> Binding<P> for Dock<P, C>
//! where
//!     P: blocking::Behavior,
//!     C: awaitable::Behavior<ExitPoint = Never>,
//! {
//!     type Child = C;
//! #   type Events = Map;
//! #
//! #   fn submachine(_parent: &P) -> &Submachine<C> {
//! #       loop {}
//! #   }
//! #
//! #   fn submachine_mut(_parent: &mut P) -> &mut Submachine<C> {
//! #       loop {}
//! #   }
//! #
//! #   fn context<'a, 'ctx, 'data: 'ctx>(
//! #       _context: &'a mut P::Context<'ctx, 'data>,
//! #   ) -> &'a mut C::Context<'ctx, 'data> {
//! #       loop {}
//! #   }
//! }
//! ```
//!
//! The same binding compiles if the child is a blocking machine:
//!
//! ```
//! use core::marker::PhantomData;
//!
//! use sotu::submachine::blocking::Binding;
//! use sotu::{EventMap, Never, Submachine, blocking};
//!
//! struct Map;
//!
//! impl<P, C> EventMap<P, C> for Map {
//! #   fn project(event: P) -> Result<C, P> {
//! #       Err(event)
//! #   }
//! #
//! #   fn embed(_event: C) -> P {
//! #       loop {}
//! #   }
//! }
//!
//! struct Dock<P, C>(PhantomData<(P, C)>);
//!
//! // The parent and the child are blocking.
//! impl<P, C> Binding<P> for Dock<P, C>
//! where
//!     P: blocking::Behavior,
//!     C: blocking::Behavior<ExitPoint = Never>,
//! {
//!     type Child = C;
//! #   type Events = Map;
//! #
//! #   fn submachine(_parent: &P) -> &Submachine<C> {
//! #       loop {}
//! #   }
//! #
//! #   fn submachine_mut(_parent: &mut P) -> &mut Submachine<C> {
//! #       loop {}
//! #   }
//! #
//! #   fn context<'a, 'ctx, 'data: 'ctx>(
//! #       _context: &'a mut P::Context<'ctx, 'data>,
//! #   ) -> &'a mut C::Context<'ctx, 'data> {
//! #       loop {}
//! #   }
//! }
//! ```
//!
//! # Failures
//!
//! A failure during the selection of the child is a failure of the selection of
//! the parent. A failure of a behavior in a transition that the child selected
//! is a failure of the child. If the child has a recovery function, the child
//! recovers inside its submachine state, which stays active. Otherwise the
//! failure is a failure of the parent. A failure while the parent enters or
//! exits the child is always a failure of the parent, also if the child has a
//! recovery function.
//!
//! The recovery of a child can end at an exit point. The parent then continues
//! as after a transition of the child to this exit point, and it does not
//! recover. The caller still receives the error of the child. If a behavior of
//! the continuation fails, the parent recovers, and the caller receives this
//! later error. If the recovery of the child entered a leaf and exited it on
//! the way to the exit point, the field holds this leaf as the record.
//! Otherwise the child has no record, and a later deep history enters it by
//! default.
//!
//! A child can recover into a final state of its top region, which completes
//! the submachine state. A failure in this completion transition is a failure
//! of the parent, and the parent recovers, because it did not recover yet.

pub mod awaitable;
pub mod blocking;
mod report;

use crate::planner::{Resumption, restore_record};
use crate::{Machine, Submachine, Target};

/// How the transition of a child that its parent enters starts.
enum Start<C: Machine> {
    /// The initial transition of the child, or the transition of the entry
    /// point.
    Initial(Option<C::EntryPoint>),

    /// The record of the child. A child without a record enters by default.
    Record,
}

impl<C: Machine> Start<C> {
    /// Returns the name of the public operation that starts in this way.
    fn operation(&self) -> &'static str {
        match self {
            Self::Initial(_) => "enter",
            Self::Record => "restore",
        }
    }
}

/// Removes what `field` holds and returns what the transition of the child
/// that `start` names begins with.
fn child_resumption<C: Machine>(field: &mut Submachine<C>, start: Start<C>) -> Resumption<C> {
    let target = match start {
        Start::Initial(entry_point) => {
            field.discard();

            match entry_point {
                Some(entry_point) => C::entry_point(entry_point),
                None => C::initial(),
            }
        }
        Start::Record => match field.take_record() {
            Some(record) => return restore_record::<C>(record),
            None => C::initial(),
        },
    };

    Resumption::Target(target)
}

/// What happened to an event that a parent offered to the child of a
/// submachine state.
///
/// The child runs the transition that it selected, and the completion events
/// that the transition causes, before the operation returns. The values of this
/// type say what the parent does next.
pub enum Dispatched<P: Machine> {
    /// The child did not handle the event, or the event map did not turn it
    /// into an event of the child.
    ///
    /// The event is the event of the parent, as it was before the operation.
    /// The parent offers it to the handler of the submachine state next.
    Unhandled(P::Event),

    /// The child ran an internal transition. The configuration of the child did
    /// not change.
    Consumed,

    /// The child deferred the event. The event is the event of the parent. It
    /// goes back to the caller, who stores it.
    Deferred(P::Event),

    /// The child ran a transition and is active in a stable configuration.
    Transitioned,

    /// The child ran a transition and reached a final state in its top region,
    /// where it stays. The parent raises the completion event of the submachine
    /// state.
    Completed,

    /// The child ran a transition to an exit point to its end, and the
    /// continuation of the binding mapped the exit point to a target of the
    /// parent. The child has exited every state and has run the effect of its
    /// transition, so the field of the child holds no configuration. It holds
    /// the exited leaf as the record. The parent runs the transition to the
    /// target with the submachine state as source.
    Exited {
        /// The target that the continuation returned.
        target: Target<P>,
    },

    /// The child ended the machine, and the root machine ends. A transition of
    /// the child went to the terminate pseudostate, or a continuation inside the
    /// child mapped an exit point to it.
    ///
    /// The child ran the effect of the transition. It ran no exit behavior
    /// unless a continuation inside the child ran the exits of its own child and
    /// submachine state.
    ///
    /// A continuation of this parent that maps an exit point of the child to the
    /// terminate pseudostate gives the result [`Dispatched::Exited`]. The parent
    /// then exits the submachine state before the machine ends.
    Terminated,
}

/// The reason why the child of a submachine state failed to handle an event.
///
/// The error is in the error type of the parent in each variant.
pub enum DispatchFailure<P: Machine> {
    /// A handler of the child failed during selection. No further function
    /// ran, and the configuration of the child did not change.
    Selection {
        /// The error that the handler returned.
        error: P::Error,

        /// The event of the parent that the operation was handling.
        event: P::Event,
    },

    /// A completion function of the child failed. The child stays active in the
    /// state that it entered last.
    Completion(P::Error),

    /// A behavior failed in a transition that the child selected, and the child
    /// recovered. The child is active in the recovery target of its recovery
    /// function, and the submachine state stays active. The error is the last
    /// error of the child.
    ///
    /// The parent then raises the completion event of the submachine state if
    /// the child is in a final state of its top region. A behavior that fails
    /// in this completion transition makes the parent recover.
    Recovered(P::Error),

    /// A behavior failed in a transition that the child selected, and the child
    /// could not recover. The child has no recovery function, or its recovery
    /// target did not enter. The child has no configuration. The failure is a
    /// failure of the transition of the parent.
    Execution(P::Error),

    /// A behavior failed in a transition that the child selected, and the
    /// recovery target of the child is the terminate pseudostate. The root
    /// machine ends. The error is the last error of the child.
    Terminated(P::Error),

    /// A behavior failed in a transition that the child selected, and the
    /// recovery of the child ended at an exit point. The continuation of the
    /// binding mapped the exit point to `target`. The child has no active leaf.
    ///
    /// The field of the child holds the leaf that the recovery exited, if it
    /// entered one, as the record. The parent runs the transition to the target
    /// with the submachine state as source, as for [`Dispatched::Exited`], and
    /// does not recover. If a behavior of this transition fails, the parent
    /// recovers from that failure.
    Exited {
        /// The last error of the child.
        error: P::Error,

        /// The target that the continuation returned.
        target: Target<P>,
    },
}

/// What a transition of the parent enters when it enters a submachine state.
///
/// The engine gives this value to the function `submachine_enter` of the parent.
/// The parent calls the operation `restore` for [`Entrance::Restored`] and the
/// operation `enter` for each other case. The case decides which transition of
/// the child the operation runs.
pub enum Entrance<P: Machine> {
    /// A value of the type `State` that names the submachine state. A target
    /// that names the state has this case, and so has a leaf that a shallow
    /// history restores. The child enters by default.
    State(P::State),

    /// A value of the type `State` that names the submachine state, which a
    /// deep history restores. The parent calls
    /// [`restore`](crate::submachine::blocking::restore), and the child enters
    /// at its record.
    Restored(P::State),

    /// A value that [`Target::submachine`] made. It
    /// names the submachine state and, if the target has one, the entry point
    /// of the child to enter through. Without an entry point the child enters
    /// by default.
    Entry(P::SubmachineEntry),
}

/// The result of the entry of a child.
pub enum Entered<P: Machine> {
    /// The child is active, and its leaf is in its field. The value is the
    /// variant of the submachine state. The child can be in a final state of
    /// its top region.
    State(P::State),

    /// The transition that entered the child, or a completion transition that
    /// followed it, went to an exit point, and the continuation of the binding
    /// mapped the exit point to a target of the parent.
    ///
    /// The child has exited every state and has run the effect of its
    /// transition, so the field of the child holds no configuration. It holds
    /// the leaf that the child exited, if it entered one, as the record. The
    /// entry behavior of the submachine state ran, so the state is active. The
    /// parent makes it the active leaf and runs the transition to the target
    /// with the submachine state as source, as for [`Dispatched::Exited`].
    Exited {
        /// The variant of the submachine state.
        state: P::State,

        /// The target that the continuation returned.
        target: Target<P>,
    },

    /// A transition of the child to the terminate pseudostate ran while the
    /// parent entered it, or a continuation inside the child mapped an exit
    /// point to it. The root machine ends.
    Terminated,
}

/// The reason why the entry of a child failed.
///
/// The error is in the error type of the parent in each variant.
pub enum EnterFailure<P: Machine> {
    /// The entry behavior of the submachine state, or a behavior of the initial
    /// transition of the child, failed. The child has no configuration. The
    /// failure is a failure of the transition of the parent.
    Execution(P::Error),

    /// A completion function of the child failed. The child is active in the
    /// state that it entered last, and its leaf is in its field. The completion
    /// event is consumed.
    Completion {
        /// The variant of the submachine state.
        state: P::State,

        /// The error that the completion function returned.
        error: P::Error,
    },
}

#[cfg(test)]
mod tests;
