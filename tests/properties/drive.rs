//! The test of a subject against the model: after every step, the engine and the
//! model agree on the result, the trace and the configuration.

use std::marker::PhantomData;

use proptest_state_machine::StateMachineTest;

use crate::reference::{Expected, Last, Move, Reference};
use crate::subject::Run;

/// The test of the subject `S`.
pub struct Drive<S>(PhantomData<fn() -> S>);

impl<S: Run> StateMachineTest for Drive<S> {
    type SystemUnderTest = S;
    type Reference = Reference<S::Fixture>;

    fn init_test(expected: &Expected) -> S {
        let (subject, step) = S::start();

        assert_eq!(
            Last::Started(step),
            expected.last,
            "the initial transition differs from the model"
        );

        subject
    }

    fn apply(mut subject: S, expected: &Expected, step: Move) -> S {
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

    fn check_invariants(subject: &S, expected: &Expected) {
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
