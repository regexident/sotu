//! Tests of the properties that only a suspending engine has: the count of
//! suspensions of a step, the single call of a suspended behavior, and the
//! order of steps.
//!
//! These tests poll the futures of the wrappers by hand, so that they see
//! each `Pending` result. Each behavior call of the test machine suspends as
//! often as the thread asks, see [`super::pending`].

use core::pin::pin;
use core::task::{Context, Poll, Waker};
use std::vec;
use std::vec::Vec;

use sotu::awaitable::{StateMachine, Uninitialized};
use sotu::{Failure, Never, Response, Target};

use super::pending::{block_on, poll_counting, set_suspensions};
use crate::machine::{
    Answer, Call, Choice, Composite, Destination, Effect, Fault, Node, Rig, RigError, Scenario,
    State, ToDeep,
};

const DEEP: Node = Node::State(State::Deep);
const BESIDE: Node = Node::State(State::Beside);

/// The event that moves the active leaf `Deep` to `Beside` with an effect.
fn deep_to_beside() -> [(Node, Answer); 1] {
    [(
        DEEP,
        Answer::Transition(Destination::State(State::Beside), Some(Effect::Taken)),
    )]
}

/// Initializes a machine that never suspends and returns it in `Deep` with an
/// empty trace.
fn started() -> (StateMachine<Rig<ToDeep, Never>>, Vec<Call>) {
    let mut trace = Vec::new();
    let machine = block_on(0, Uninitialized::new(Rig::new()).init(&mut trace));

    trace.clear();

    (machine, trace)
}

#[test]
fn behavior_that_suspends_three_times_is_called_once_during_init() {
    let mut trace = Vec::new();

    set_suspensions(3);

    let (machine, pending) =
        poll_counting(Uninitialized::new(Rig::<ToDeep, Never>::new()).init(&mut trace));

    // Four behavior calls, each of which suspends three times.
    assert_eq!(pending, 12);
    assert_eq!(
        trace,
        vec![
            Call::Effect(Effect::Start),
            Call::CompositeEntry(Composite::Outer),
            Call::CompositeEntry(Composite::Inner),
            Call::StateEntry(State::Deep),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Deep));
}

#[test]
fn behavior_that_suspends_three_times_is_called_once_during_a_transition() {
    let (mut machine, mut trace) = started();

    set_suspensions(3);

    let (response, pending) = poll_counting(machine.handle(deep_to_beside(), &mut trace));

    // Four behavior calls, each of which suspends three times.
    assert_eq!(pending, 12);
    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Deep),
            Call::StateExit(State::Deep),
            Call::Effect(Effect::Taken),
            Call::StateEntry(State::Beside),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Beside));
}

/// The initial leaf is `Deep`. The choice `InInner` goes to `Beside`.
struct ChoosesBeside;

impl Scenario for ChoosesBeside {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::state(State::Deep)
    }

    fn choice<E: RigError>(_choice: Choice, _performed: Option<Effect>) -> Target<Rig<Self, E>> {
        Target::state(State::Beside).with(Effect::Chosen)
    }
}

#[test]
fn choice_function_that_suspends_three_times_is_called_once_and_its_target_runs_after_it() {
    let mut trace = Vec::new();
    let mut machine = block_on(
        0,
        Uninitialized::new(Rig::<ChoosesBeside, Never>::new()).init(&mut trace),
    );
    let event = [(
        DEEP,
        Answer::Transition(Destination::Choice(Choice::InInner), Some(Effect::Taken)),
    )];

    trace.clear();
    set_suspensions(3);

    let (response, pending) = poll_counting(machine.handle(event, &mut trace));

    // Six behavior calls, each of which suspends three times. The choice
    // function is one of them.
    assert_eq!(pending, 18);
    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Deep),
            Call::StateExit(State::Deep),
            Call::Effect(Effect::Taken),
            Call::Choice(Choice::InInner),
            Call::Effect(Effect::Chosen),
            Call::StateEntry(State::Beside),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Beside));
}

#[test]
fn step_of_behaviors_that_never_suspend_completes_in_the_first_poll() {
    let (mut machine, mut trace) = started();

    set_suspensions(0);

    let (response, pending) = poll_counting(machine.handle(deep_to_beside(), &mut trace));

    assert_eq!(pending, 0);
    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    assert_eq!(machine.state(), Some(&State::Beside));
}

// sotu[verify vp.traversal-duration]
// uml[verify sm.trans.traversal-duration]
#[test]
fn traversal_takes_as_many_polls_as_its_behaviors_suspend() {
    let (mut machine, mut trace) = started();

    set_suspensions(2);

    let mut pending = 0;
    let response = {
        let mut step = pin!(machine.handle(deep_to_beside(), &mut trace));
        let mut context = Context::from_waker(Waker::noop());

        // The handler of `Deep` is the first call. It suspends twice, so the
        // step has no result after the first and the second poll, and it has
        // none after the third poll, because the exit behavior then suspends.
        for _ in 0..3 {
            assert!(step.as_mut().poll(&mut context).is_pending());
            pending += 1;
        }

        loop {
            match step.as_mut().poll(&mut context) {
                Poll::Ready(response) => break response,
                Poll::Pending => pending += 1,
            }
        }
    };

    // Four behavior calls, each of which suspends twice.
    assert_eq!(pending, 8);
    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    assert_eq!(machine.state(), Some(&State::Beside));
}

// The exclusion of a second step while the first step is busy follows from
// the exclusive borrow that the future of `handle` holds. Tracey does not read
// doc tests, so the doc test of `StateMachine::handle` with the expected error
// E0499 is the proof of that clause. This test proves the observable order: the
// second event is dispatched only after the first step ended and left a stable
// configuration.
// sotu[verify vp.traversal-duration]
// uml[verify sm.evt.no-dispatch-while-busy]
// uml[verify sm.evt.interruption-permitted]
#[test]
fn suspended_step_resumes_and_completes_before_the_next_event_runs() {
    let (mut machine, mut trace) = started();

    set_suspensions(1);

    let first_response = {
        let mut context = Context::from_waker(Waker::noop());
        let mut first = pin!(machine.handle(deep_to_beside(), &mut trace));

        // The step is suspended in the middle of its first call.
        assert!(first.as_mut().poll(&mut context).is_pending());

        // The step resumes when it is polled again, and it completes.
        loop {
            if let Poll::Ready(response) = first.as_mut().poll(&mut context) {
                break response;
            }
        }
    };

    assert!(
        matches!(first_response, Ok(Response::Transitioned)),
        "{first_response:?}"
    );
    // The step left a stable configuration before the second event.
    assert_eq!(machine.state(), Some(&State::Beside));
    assert!(!machine.is_poisoned());

    let second = [(
        BESIDE,
        Answer::Transition(Destination::State(State::Deep), None),
    )];
    let (second_response, _) = poll_counting(machine.handle(second, &mut trace));

    assert!(
        matches!(second_response, Ok(Response::Transitioned)),
        "{second_response:?}"
    );
    // The calls of the second event follow the last call of the first event.
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Deep),
            Call::StateExit(State::Deep),
            Call::Effect(Effect::Taken),
            Call::StateEntry(State::Beside),
            Call::StateEvent(State::Beside),
            Call::StateExit(State::Beside),
            Call::StateEntry(State::Deep),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Deep));
}

#[test]
fn behavior_that_suspends_before_it_fails_is_called_once_and_poisons_the_machine() {
    let mut trace = Vec::new();
    let call = Call::StateExit(State::Deep);
    let mut machine = block_on(
        0,
        Uninitialized::new(Rig::<ToDeep, Fault>::failing_on(call)).try_init(&mut trace),
    )
    .unwrap_or_else(|_| panic!("the initial transition does not call {call:?}"));

    trace.clear();
    set_suspensions(3);

    let (response, pending) = poll_counting(machine.handle(deep_to_beside(), &mut trace));

    // The handler and the exit behavior each suspend three times.
    assert_eq!(pending, 6);
    assert_eq!(trace, vec![Call::StateEvent(State::Deep), call]);

    let Err(Failure::Execution(failed)) = response else {
        panic!("the exit behavior failed: {response:?}");
    };

    assert_eq!(failed.error, Fault(call));
    assert!(!failed.recovered);
    assert!(machine.is_poisoned());
    assert_eq!(machine.state(), None);
}
