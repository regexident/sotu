//! The test of the blocking and the awaitable variant of a fixture against
//! each other.
//!
//! Both subjects take every step of a random sequence. After each step they
//! must agree on the result, the trace of the behavior calls, the
//! configuration, the termination and the poisoned status. The awaitable
//! fixtures suspend as often as the payload of the step asks, so the test also
//! shows that a suspension does not change what a step does.
//!
//! The model only produces the steps. Its answers take no part in the
//! comparison, so a difference between the two drivers fails this test also if
//! the model agrees with one of them.

use std::marker::PhantomData;

use proptest_state_machine::StateMachineTest;

use crate::reference::{Expected, Move, Reference};
use crate::subject::{Fixture, Run};

/// The test of the blocking subject `B` against the awaitable subject `A`.
pub struct Twin<B, A>(PhantomData<fn() -> (B, A)>);

/// The two subjects of a test case.
pub struct Pair<B, A> {
    blocking: B,
    awaitable: A,
}

impl<B: Run, A: Run> StateMachineTest for Twin<B, A> {
    type SystemUnderTest = Pair<B, A>;
    type Reference = Reference<B::Fixture>;

    fn init_test(_expected: &Expected) -> Pair<B, A> {
        assert_eq!(
            <B::Fixture as Fixture>::KINDS,
            <A::Fixture as Fixture>::KINDS,
            "the variants answer different numbers of event kinds"
        );
        assert_eq!(
            <B::Fixture as Fixture>::description(),
            <A::Fixture as Fixture>::description(),
            "the variants have different descriptions"
        );

        let (blocking, blocking_step) = B::start();
        let (awaitable, awaitable_step) = A::start();

        assert_eq!(
            blocking_step, awaitable_step,
            "the initial transitions differ between the modes"
        );

        Pair {
            blocking,
            awaitable,
        }
    }

    fn apply(mut pair: Pair<B, A>, _expected: &Expected, step: Move) -> Pair<B, A> {
        match step {
            Move::Send(input) => assert_eq!(
                pair.blocking.send(input),
                pair.awaitable.send(input),
                "the step of an event differs between the modes"
            ),
            Move::Reset(failing) => assert_eq!(
                pair.blocking.reset(failing),
                pair.awaitable.reset(failing),
                "the step of a reset differs between the modes"
            ),
            Move::Resume(configuration) => {
                pair.blocking = pair.blocking.resume(&configuration);
                pair.awaitable = pair.awaitable.resume(&configuration);
            }
        }

        pair
    }

    fn check_invariants(pair: &Pair<B, A>, _expected: &Expected) {
        assert_eq!(
            pair.blocking.configuration(),
            pair.awaitable.configuration(),
            "the configurations differ between the modes"
        );
        assert_eq!(
            pair.blocking.termination(),
            pair.awaitable.termination(),
            "the terminations differ between the modes"
        );
        assert_eq!(
            pair.blocking.is_poisoned(),
            pair.awaitable.is_poisoned(),
            "the poisoned statuses differ between the modes"
        );
    }
}
