//! The test of a step whose future the caller drops before the step is
//! complete.
//!
//! Next to the steps of the model test, a test case has steps that poll the
//! future of an event or of a `reset` a number of times and then drop it. The
//! fixtures suspend each call as often as the payload of the step asks, and a
//! call writes its entry to the trace before it suspends. The model does not
//! know suspension, so the reference works out from the trace of the model
//! what the drop does:
//!
//! - A future that nobody polled changes nothing.
//! - A future that completes within its polls is a step of the model test.
//! - A future that the caller drops earlier poisons the machine. Its trace
//!   holds the calls that started before the drop and no later call. The machine
//!   rejects the next event and returns it, and `reset` puts the machine back to
//!   work as a machine that started anew.
//!
//! The reference needs from the model the trace of the undropped step only. It
//! derives the poisoned status and the reset from the rules above, so the model
//! holds no knowledge about the engines.

use std::marker::PhantomData;

use proptest::prelude::*;
use proptest_state_machine::{ReferenceStateMachine, StateMachineTest};
use sotu::Machine;
use sotu::awaitable::Behavior;

use crate::awaitable::{AwaitableSubject, Polled};
use crate::drive::Drive;
use crate::harness::{Failing, Input, Kinds, Log, pauses};
use crate::model::{Call, CallKind, Failed, Failure, Model, Rejection, Step};
use crate::reference::{Expected, Last, Move, Reference, arm};
use crate::subject::{Fixture, Run};

// MARK: Reference

/// The step that the caller polls and drops.
#[derive(Copy, Clone, Debug)]
pub enum Action {
    /// Handle the event.
    Send(Input),
    /// Reset the machine with the given failing calls.
    Reset(Failing),
}

/// One step of a test case.
#[derive(Clone, Debug)]
pub enum Op {
    /// A step of the model test.
    Plain(Move),
    /// Poll the future of `action` `polls` times and then drop it. If the drop
    /// poisons the machine, `probe` is the event that the test offers to the
    /// poisoned machine.
    Cut {
        action: Action,
        polls: usize,
        probe: Input,
    },
}

/// What the reference expects from a step.
#[derive(Clone, Debug)]
pub enum Prediction {
    /// A step of the model test, or the start of the test case.
    Plain,
    /// The caller never polled the future, so the machine is as before.
    Untouched,
    /// The future completed within its polls.
    Finished,
    /// The drop poisoned the machine. `calls` are the calls that started before
    /// the drop, and `recovery` is the result of the `reset` that follows.
    Poisoned {
        calls: Vec<Call>,
        recovery: Step<(), Failed>,
    },
}

/// The state of the reference: the model, the result of its last step and what
/// the last step of the subject has to do.
#[derive(Clone, Debug)]
pub struct Plan {
    pub expected: Expected,
    pub prediction: Prediction,
}

/// The reference state machine of the fixture `F`.
pub struct Cutting<F>(PhantomData<fn() -> F>);

impl<F: Fixture> ReferenceStateMachine for Cutting<F> {
    type State = Plan;
    type Transition = Op;

    fn init_state() -> BoxedStrategy<Plan> {
        Reference::<F>::init_state()
            .prop_map(|expected| Plan {
                expected,
                prediction: Prediction::Plain,
            })
            .boxed()
    }

    fn transitions(plan: &Plan) -> BoxedStrategy<Op> {
        let kinds = Kinds(F::KINDS);
        let action = prop_oneof![
            4 => any_with::<Input>(kinds).prop_map(Action::Send),
            1 => any::<Failing>().prop_map(Action::Reset),
        ];
        let polls = prop_oneof![
            1 => Just(0),
            6 => 1..8_usize,
            4 => 8..40_usize,
        ];
        let cut =
            (action, polls, any_with::<Input>(kinds)).prop_map(|(action, polls, probe)| Op::Cut {
                action,
                polls,
                probe,
            });

        prop_oneof![
            3 => Reference::<F>::transitions(&plan.expected).prop_map(Op::Plain),
            2 => cut,
        ]
        .boxed()
    }

    fn apply(plan: Plan, op: &Op) -> Plan {
        let (action, polls) = match op {
            Op::Plain(step) => {
                return Plan {
                    expected: Reference::<F>::apply(plan.expected, step),
                    prediction: Prediction::Plain,
                };
            }
            Op::Cut { action, polls, .. } => (action, *polls),
        };
        let description = F::description();
        let mut undropped = plan.expected.model.clone();
        let (bits, full) = match action {
            Action::Send(input) => {
                arm(&mut undropped, &description, input.bits);

                (input.bits, undropped.handle((*input).into()).trace)
            }
            Action::Reset(failing) => {
                arm(&mut undropped, &description, failing.0);

                (failing.0, undropped.reset().trace)
            }
        };

        // The drop of state-local data is no call, and no future suspends for it.
        let calls: Vec<Call> = full
            .into_iter()
            .filter(|call| call.kind != CallKind::Dropped)
            .collect();
        let per_call = pauses(bits);
        let suspensions = calls.len() * per_call;

        if polls == 0 {
            return Plan {
                expected: plan.expected,
                prediction: Prediction::Untouched,
            };
        }

        if polls > suspensions {
            let step = match action {
                Action::Send(input) => Move::Send(*input),
                Action::Reset(failing) => Move::Reset(*failing),
            };

            return Plan {
                expected: Reference::<F>::apply(plan.expected, &step),
                prediction: Prediction::Finished,
            };
        }

        // The call that owns suspension number `polls` wrote its entry before it
        // suspended, so it is the last call of the trace.
        let started = polls.div_ceil(per_call);
        let mut model = Model::new(description);
        let recovery = model.init();

        Plan {
            expected: Expected {
                model,
                last: Last::Started(recovery.clone()),
            },
            prediction: Prediction::Poisoned {
                calls: calls[..started].to_vec(),
                recovery,
            },
        }
    }
}

// MARK: Subject

/// The test of the awaitable fixture `F` against the reference of [`Cutting`].
pub struct Cut<F>(PhantomData<fn() -> F>);

impl<F> StateMachineTest for Cut<F>
where
    F: Fixture + Behavior + Machine<Context<'static, 'static> = Log>,
{
    type SystemUnderTest = AwaitableSubject<F>;
    type Reference = Cutting<F>;

    fn init_test(plan: &Plan) -> AwaitableSubject<F> {
        <Drive<AwaitableSubject<F>> as StateMachineTest>::init_test(&plan.expected)
    }

    fn apply(mut subject: AwaitableSubject<F>, plan: &Plan, op: Op) -> AwaitableSubject<F> {
        let (action, polls, probe) = match op {
            Op::Plain(step) => {
                return <Drive<AwaitableSubject<F>> as StateMachineTest>::apply(
                    subject,
                    &plan.expected,
                    step,
                );
            }
            Op::Cut {
                action,
                polls,
                probe,
            } => (action, polls, probe),
        };
        let polled = match action {
            Action::Send(input) => match subject.send_cut(input, polls) {
                Polled::Finished(step) => Polled::Finished(Last::Handled(step)),
                Polled::Dropped(trace) => Polled::Dropped(trace),
            },
            Action::Reset(failing) => match subject.reset_cut(failing, polls) {
                Polled::Finished(step) => Polled::Finished(Last::Reset(step)),
                Polled::Dropped(trace) => Polled::Dropped(trace),
            },
        };

        match (&plan.prediction, polled) {
            (Prediction::Untouched, Polled::Dropped(trace)) => assert_eq!(
                trace,
                [],
                "the engine ran a call for a future that nobody polled"
            ),
            (Prediction::Finished, Polled::Finished(last)) => assert_eq!(
                last, plan.expected.last,
                "the step that completed differs from the model"
            ),
            (Prediction::Poisoned { calls, recovery }, Polled::Dropped(trace)) => {
                // The drop of the leaf adds an entry for its data to the trace.
                // The drop is no call of the step.
                let started: Vec<Call> = trace
                    .into_iter()
                    .filter(|call| call.kind != CallKind::Dropped)
                    .collect();

                assert_eq!(
                    &started, calls,
                    "the calls before the drop differ from the model"
                );
                assert!(subject.is_poisoned(), "the dropped step left no poison");
                assert_eq!(subject.configuration(), None);
                assert_eq!(subject.termination(), None);
                assert_eq!(
                    subject.send(probe),
                    Step {
                        result: Err(Failure::Rejected {
                            event: probe.into(),
                            reason: Rejection::Poisoned,
                        }),
                        trace: Vec::new(),
                    },
                    "the poisoned machine did not reject the event and return it"
                );
                assert!(subject.is_poisoned());
                assert_eq!(
                    &subject.reset(Failing(0)),
                    recovery,
                    "the reset of the poisoned machine differs from a new machine"
                );
            }
            (prediction, polled) => {
                panic!("the step ended as {polled:?}, but the reference expects {prediction:?}")
            }
        }

        subject
    }

    fn check_invariants(subject: &AwaitableSubject<F>, plan: &Plan) {
        <Drive<AwaitableSubject<F>> as StateMachineTest>::check_invariants(subject, &plan.expected);
    }
}
