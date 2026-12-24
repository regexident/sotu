//! Tests of a machine whose error type is `Never`.

use std::vec;

use super::started;
use crate::machine::{Answer, Call, Destination, Event, Node, State, ToDeep};
use sotu::{Failure, Response};

#[test]
fn machine_with_the_error_type_never_has_no_failure_other_than_rejection() {
    let (mut machine, mut trace) = started::<ToDeep>();
    let event = Event::from([(
        Node::State(State::Deep),
        Answer::Transition(Destination::State(State::Beside), None),
    )]);

    let result = machine.handle(event, &mut trace);

    // The match has no arm for `Failure::Selection`, `Failure::Completion` and
    // `Failure::Execution`. It compiles only because each of them holds a
    // value of the type `Never`, which has no value.
    match result {
        Ok(response) => assert!(matches!(response, Response::Transitioned), "{response:?}"),
        Err(Failure::Rejected { event, reason }) => {
            panic!("rejected {event:?}: {reason:?}")
        }
    }
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Deep),
            Call::StateExit(State::Deep),
            Call::StateEntry(State::Beside),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Beside));
}
