//! The results that the operations of a submachine state report to the parent.
//!
//! The operations of both modes run the engine of the child, and the engine
//! returns its own values. The functions of this module turn these values into
//! the results of [`crate::submachine`]. They call no behavior, so they exist
//! once for both modes.

use crate::Machine;
use crate::planner::{Conclusion, Interruption, Recovery, StepFailure, Stepped};
use crate::submachine::{DispatchFailure, Dispatched, EnterFailure, Entered};

/// Returns what a parent learns from one step of the child, apart from the
/// conclusions that leave through an exit point.
///
/// `embed` turns an event of the child into an event of the parent. The function
/// converts each error of the child with [`From`].
///
/// The operation `dispatch` maps a step that left the child through an exit
/// point before it calls this function. A parent that gives such a step to this
/// function has made a logic error. A debug build asserts this, and a release
/// build ends the root machine.
pub(crate) fn dispatched<P, C>(
    stepped: Result<Stepped<C>, StepFailure<C>>,
    embed: impl FnOnce(C::Event) -> P::Event,
) -> Result<Dispatched<P>, DispatchFailure<P>>
where
    P: Machine,
    C: Machine,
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
            Conclusion::Exited(_) => {
                debug_assert!(false, "an exit point needs the continuation of the parent");

                Ok(Dispatched::Terminated)
            }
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
            // A recovery target that is an exit point leaves the child, and the
            // continuation of the parent does not map the exit point of a
            // recovery. The parent takes it as a failure that the child could
            // not recover from.
            Recovery::Ended(error, Conclusion::Exited(_)) => {
                DispatchFailure::Execution(error.into())
            }
        }),
    }
}

/// Returns what a parent learns from the entry of the child.
///
/// `active` is `true` if the entry left a leaf in the field of the child, and
/// `state` is the variant of the submachine state. The function converts each
/// error of the child with [`From`].
///
/// An entry that settles or completes always leaves a leaf. If it left none, a
/// debug build asserts, and a release build reports [`Entered::Terminated`], so
/// that the parent has no leaf for a child without a leaf. A completion failure
/// without a leaf is an execution failure.
///
/// The parent has no continuation for an entry. An entry that ends at an exit
/// point of the child is a logic error. A debug build asserts this, and a
/// release build reports [`Entered::Terminated`].
pub(crate) fn entered<P, C>(
    result: Result<Conclusion<C>, Interruption<C::Error>>,
    active: bool,
    state: P::State,
) -> Result<Entered<P>, EnterFailure<P>>
where
    P: Machine,
    C: Machine,
    P::Error: From<C::Error>,
{
    match result {
        Ok(Conclusion::Settled | Conclusion::Completed) => {
            if active {
                Ok(Entered::State(state))
            } else {
                debug_assert!(false, "an entry that settles leaves a leaf of the child");

                Ok(Entered::Terminated)
            }
        }
        Ok(Conclusion::Terminated) => Ok(Entered::Terminated),
        Ok(Conclusion::Exited(_)) => {
            debug_assert!(
                false,
                "the entry of a submachine cannot end at an exit point of the submachine"
            );

            Ok(Entered::Terminated)
        }
        Err(Interruption::Completion(error)) => Err(if active {
            EnterFailure::Completion {
                state,
                error: error.into(),
            }
        } else {
            debug_assert!(false, "a completion failure leaves a leaf of the child");

            EnterFailure::Execution(error.into())
        }),
        Err(Interruption::Execution(error)) => Err(EnterFailure::Execution(error.into())),
    }
}
