//! The test of a fixture against the model: after every step, the engine and the
//! model agree on the result, the trace and the configuration.

use std::marker::PhantomData;

use proptest_state_machine::StateMachineTest;
use sotu::Machine;

use crate::harness::Log;
use crate::reference::{Expected, Last, Move, Reference};
use crate::subject::{Fixture, Subject};

/// The test of the fixture `F`.
pub struct Drive<F>(PhantomData<fn() -> F>);

impl<F> StateMachineTest for Drive<F>
where
    F: Fixture + Machine<Context<'static, 'static> = Log>,
{
    type SystemUnderTest = Subject<F>;
    type Reference = Reference<F>;

    fn init_test(expected: &Expected) -> Subject<F> {
        let (subject, step) = Subject::start();

        assert_eq!(
            Last::Started(step),
            expected.last,
            "the initial transition differs from the model"
        );

        subject
    }

    fn apply(mut subject: Subject<F>, expected: &Expected, step: Move) -> Subject<F> {
        let actual = match step {
            Move::Send(input) => Last::Handled(subject.send(input)),
            Move::Reset(failing) => Last::Reset(subject.reset(failing)),
            Move::Resume(configuration) => {
                subject = subject.resume(&configuration);

                Last::Resumed
            }
        };

        assert_eq!(
            actual, expected.last,
            "the result of the step differs from the model"
        );

        subject
    }

    fn check_invariants(subject: &Subject<F>, expected: &Expected) {
        let model = &expected.model;

        assert_eq!(
            subject.configuration().as_ref(),
            model.configuration(),
            "the configuration differs from the model"
        );
        assert_eq!(
            subject.termination(),
            model.termination(),
            "the termination differs from the model"
        );
        assert_eq!(
            subject.is_poisoned(),
            model.is_poisoned(),
            "the poisoned status differs from the model"
        );
    }
}
