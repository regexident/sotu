//! The results that the operations of a submachine state report to the parent.
//!
//! The operations of both modes run the engine of the child, and the engine
//! returns its own values. The functions of this module turn these values into
//! the results of [`crate::submachine`]. They call no behavior, so they exist
//! once for both modes.

use crate::planner::{Conclusion, Interruption, Recovery, StepFailure, Stepped};
use crate::submachine::{DispatchFailure, Dispatched, EnterFailure, Entered};
use crate::{Machine, Never};

/// Returns what a parent learns from one step of the child.
///
/// `embed` turns an event of the child into an event of the parent. The function
/// converts each error of the child with [`From`].
pub(crate) fn dispatched<P, C>(
    stepped: Result<Stepped<C>, StepFailure<C>>,
    embed: impl FnOnce(C::Event) -> P::Event,
) -> Result<Dispatched<P>, DispatchFailure<P>>
where
    P: Machine,
    C: Machine<ExitPoint = Never>,
    P::Error: From<C::Error>,
{
    match stepped {
        Ok(Stepped::Discarded(event)) => Ok(Dispatched::Unhandled(embed(event))),
        Ok(Stepped::Consumed) => Ok(Dispatched::Consumed),
        Ok(Stepped::Deferred(event)) => Ok(Dispatched::Deferred(embed(event))),
        Ok(Stepped::Concluded(conclusion)) => match conclusion {
            Conclusion::Settled => Ok(Dispatched::Transitioned),
            Conclusion::Completed => Ok(Dispatched::Completed),
            Conclusion::Terminated => Ok(Dispatched::Terminated),
            Conclusion::Exited(exit_point) => match exit_point {},
        },
        Err(StepFailure::Selection(failure)) => Err(DispatchFailure::Selection {
            error: failure.error.into(),
            event: embed(failure.event),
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

/// Returns what a parent learns from the entry of the child.
///
/// `leaf` is the leaf that the entry left, and `state` makes the variant of the
/// submachine state that holds it. The function converts each error of the child
/// with [`From`].
///
/// An entry that settles or completes always leaves a leaf. If it left none, a
/// debug build asserts, and a release build reports [`Entered::Terminated`], so
/// that the parent has no variant that holds a child without a leaf. A
/// completion failure without a leaf is an execution failure.
pub(crate) fn entered<P, C>(
    result: Result<Conclusion<C>, Interruption<C::Error>>,
    leaf: Option<C::State>,
    state: impl FnOnce(C::State) -> P::State,
) -> Result<Entered<P>, EnterFailure<P>>
where
    P: Machine,
    C: Machine<ExitPoint = Never>,
    P::Error: From<C::Error>,
{
    match result {
        Ok(Conclusion::Settled | Conclusion::Completed) => match leaf {
            Some(leaf) => Ok(Entered::State(state(leaf))),
            None => {
                debug_assert!(false, "an entry that settles leaves a leaf of the child");

                Ok(Entered::Terminated)
            }
        },
        Ok(Conclusion::Terminated) => Ok(Entered::Terminated),
        Ok(Conclusion::Exited(exit_point)) => match exit_point {},
        Err(Interruption::Completion(error)) => Err(match leaf {
            Some(leaf) => EnterFailure::Completion {
                state: state(leaf),
                error: error.into(),
            },
            None => {
                debug_assert!(false, "a completion failure leaves a leaf of the child");

                EnterFailure::Execution(error.into())
            }
        }),
        Err(Interruption::Execution(error)) => Err(EnterFailure::Execution(error.into())),
    }
}
