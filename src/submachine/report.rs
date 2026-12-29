//! What the operations of a submachine state do with the values of the engine.
//!
//! The operations of both modes run the engine of the child, and the engine
//! returns its own values. The functions of this module turn these values into
//! the results of [`crate::submachine`], and decide what the field of the child
//! keeps: its leaf as the active leaf or as the record, or nothing. They run no
//! behavior, so they exist once for both modes.

use crate::planner::{Conclusion, Interruption, Recovery, StepFailure, Stepped};
use crate::submachine::{DispatchFailure, Dispatched, EnterFailure, Entered};
use crate::{Machine, Submachine, Target};

/// Returns what a parent learns from one step of the child, and changes `field`
/// to match.
///
/// `exit_point` maps an exit point that the step reached to the target that
/// continues it. `embed` turns an event of the child into an event of the
/// parent. The function converts each error of the child with [`From`].
///
/// A step that left the child through an exit point keeps the exited leaf as the
/// record. A child that ended, or that failed without a recovery, keeps no
/// configuration.
// sotu[impl submachine.record]
pub(crate) fn dispatched<P, C>(
    field: &mut Submachine<C>,
    stepped: Result<Stepped<C>, StepFailure<C>>,
    exit_point: impl FnOnce(C::ExitPoint) -> Target<P>,
    embed: impl FnOnce(C::Event) -> P::Event,
) -> Result<Dispatched<P>, DispatchFailure<P>>
where
    P: Machine,
    C: Machine,
    P::Error: From<C::Error>,
{
    let reported = match stepped {
        Ok(Stepped::Discarded(event)) => Ok(Dispatched::Unhandled(embed(event))),
        Ok(Stepped::Consumed) => Ok(Dispatched::Consumed),
        Ok(Stepped::Deferred(event)) => Ok(Dispatched::Deferred(embed(event))),
        Ok(Stepped::Concluded(conclusion)) => match conclusion {
            Conclusion::Settled => Ok(Dispatched::Transitioned),
            Conclusion::Completed => Ok(Dispatched::Completed),
            Conclusion::Terminated => Ok(Dispatched::Terminated),
            // The child ran the whole transition, so it has no configuration.
            // The parent runs the rest.
            Conclusion::Exited(reached) => {
                field.keep_as_record();

                Ok(Dispatched::Exited {
                    target: exit_point(reached),
                })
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
            // not recover from. The recovery exited each state of the child, so
            // the leaf that the field holds is not active.
            Recovery::Ended(error, Conclusion::Exited(_)) => {
                field.drop_exited_leaf();

                DispatchFailure::Execution(error.into())
            }
        }),
    };

    // No behavior runs for what such a child leaves.
    if matches!(
        reported,
        Ok(Dispatched::Terminated)
            | Err(DispatchFailure::Execution(_) | DispatchFailure::Terminated(_))
    ) {
        field.discard();
    }

    reported
}

/// Returns what a parent learns from the entry of the child, and changes `field`
/// to match.
///
/// `state` is the variant of the submachine state. The function converts each
/// error of the child with [`From`].
///
/// An entry that settles or completes always leaves a leaf. If it left none, a
/// debug build asserts, and a release build reports [`Entered::Terminated`], so
/// that the parent has no leaf for a child without a leaf. A completion failure
/// without a leaf is an execution failure.
///
/// An entry that ends at an exit point of the child leaves no active leaf.
/// `exit_point` maps the exit point to the target that continues it, and the
/// field keeps the leaf that the child exited as the record. A child that
/// terminated, or that failed to execute, keeps no configuration.
pub(crate) fn entered<P, C>(
    field: &mut Submachine<C>,
    result: Result<Conclusion<C>, Interruption<C::Error>>,
    state: P::State,
    exit_point: impl FnOnce(C::ExitPoint) -> Target<P>,
) -> Result<Entered<P>, EnterFailure<P>>
where
    P: Machine,
    C: Machine,
    P::Error: From<C::Error>,
{
    let active = field.leaf.is_some();

    let entered = match result {
        Ok(Conclusion::Settled | Conclusion::Completed) => {
            if active {
                Ok(Entered::State(state))
            } else {
                debug_assert!(false, "an entry that settles leaves a leaf of the child");

                Ok(Entered::Terminated)
            }
        }
        Ok(Conclusion::Terminated) => Ok(Entered::Terminated),
        Ok(Conclusion::Exited(reached)) => Ok(Entered::Exited {
            state,
            target: exit_point(reached),
        }),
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
    };

    match entered {
        // sotu[impl submachine.record]
        Ok(Entered::Exited { .. }) => field.keep_as_record(),
        // A child that did not settle keeps no configuration.
        Ok(Entered::Terminated) | Err(EnterFailure::Execution(_)) => field.discard(),
        Ok(Entered::State(_)) | Err(EnterFailure::Completion { .. }) => {}
    }

    entered
}

/// Changes `field` to match the exit of the child, and returns the error of the
/// exit, if it failed.
///
/// `result` holds the leaf that the exit removed from the child. The field keeps
/// this leaf as the record.
// sotu[impl submachine.record]
pub(crate) fn exited<C: Machine>(
    field: &mut Submachine<C>,
    result: Result<Option<C::State>, C::Error>,
) -> Result<(), C::Error> {
    match result {
        Ok(leaf) => field.record(leaf),
        Err(error) => {
            // A child that fails to exit does not stay in the field, so that its
            // state-local data drops before the parent recovers.
            field.discard();

            return Err(error);
        }
    }

    Ok(())
}
