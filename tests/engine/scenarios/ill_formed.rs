//! Tests of the local transitions that are ill-formed.
//!
//! A simple state cannot answer a local transition, and the target of a local
//! transition must be properly inside the composite state that answers it. A
//! debug build asserts. A release build takes the transition as an external
//! transition, so each release test expects the trace of the external
//! transition with the same source and target.

use std::vec::Vec;

use super::rig::{Answer, Call, Composite, Destination, Effect, Node, Scenario, State};
use super::started;
use crate::Response;

const DEEP: Node = Node::State(State::Deep);
const INNER: Node = Node::Composite(Composite::Inner);

/// Starts the machine of the scenario and offers it an event in which
/// `answerer` answers with a local transition to `destination` and an effect.
///
/// Returns the trace and the active leaf after the event.
fn handle_local<S: Scenario>(
    answerer: Node,
    destination: Destination,
) -> (Vec<Call>, Option<State>) {
    let (mut machine, mut trace) = started::<S>();

    let response = machine.handle(
        [(
            answerer,
            Answer::LocalTransition(destination, Some(Effect::Taken)),
        )],
        &mut trace,
    );

    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );

    (trace, machine.state().copied())
}

#[cfg(debug_assertions)]
mod debug {
    use super::*;
    use crate::blocking::tests::rig::{ToBeside, ToDeep};

    #[test]
    #[should_panic(expected = "ill-formed local transition")]
    fn simple_state_as_the_answering_state_asserts() {
        let _ = handle_local::<ToDeep>(DEEP, Destination::State(State::Shallow));
    }

    #[test]
    #[should_panic(expected = "ill-formed local transition")]
    fn sibling_of_the_composite_as_the_target_asserts() {
        let _ = handle_local::<ToDeep>(INNER, Destination::State(State::Shallow));
    }

    #[test]
    #[should_panic(expected = "ill-formed local transition")]
    fn state_outside_the_composite_as_the_target_asserts() {
        let _ = handle_local::<ToDeep>(INNER, Destination::State(State::Aux));
    }

    #[test]
    #[should_panic(expected = "ill-formed local transition")]
    fn composite_itself_as_the_target_asserts() {
        let _ = handle_local::<ToBeside>(INNER, Destination::Composite(Composite::Inner));
    }

    #[test]
    #[should_panic(expected = "ill-formed local transition")]
    fn containing_composite_as_the_target_asserts() {
        let _ = handle_local::<ToDeep>(INNER, Destination::Composite(Composite::Outer));
    }
}

#[cfg(not(debug_assertions))]
mod release {
    use std::vec;

    use super::*;
    use crate::blocking::tests::rig::{ToBeside, ToDeep};

    // sotu[verify illformed.local]
    #[test]
    fn simple_state_as_the_answering_state_is_taken_as_external() {
        let (trace, leaf) = handle_local::<ToDeep>(DEEP, Destination::State(State::Shallow));

        assert_eq!(
            trace,
            vec![
                Call::StateEvent(State::Deep),
                Call::StateExit(State::Deep),
                Call::CompositeExit(Composite::Inner),
                Call::Effect(Effect::Taken),
                Call::StateEntry(State::Shallow),
            ]
        );
        assert_eq!(leaf, Some(State::Shallow));
    }

    // sotu[verify illformed.local]
    #[test]
    fn sibling_of_the_composite_as_the_target_is_taken_as_external() {
        let (trace, leaf) = handle_local::<ToDeep>(INNER, Destination::State(State::Shallow));

        assert_eq!(
            trace,
            vec![
                Call::StateEvent(State::Deep),
                Call::CompositeEvent(Composite::Inner),
                Call::StateExit(State::Deep),
                Call::CompositeExit(Composite::Inner),
                Call::Effect(Effect::Taken),
                Call::StateEntry(State::Shallow),
            ]
        );
        assert_eq!(leaf, Some(State::Shallow));
    }

    // sotu[verify illformed.local]
    #[test]
    fn state_outside_the_composite_as_the_target_is_taken_as_external() {
        let (trace, leaf) = handle_local::<ToDeep>(INNER, Destination::State(State::Aux));

        assert_eq!(
            trace,
            vec![
                Call::StateEvent(State::Deep),
                Call::CompositeEvent(Composite::Inner),
                Call::StateExit(State::Deep),
                Call::CompositeExit(Composite::Inner),
                Call::CompositeExit(Composite::Outer),
                Call::Effect(Effect::Taken),
                Call::CompositeEntry(Composite::Side),
                Call::StateEntry(State::Aux),
            ]
        );
        assert_eq!(leaf, Some(State::Aux));
    }

    // sotu[verify illformed.local]
    #[test]
    fn composite_itself_as_the_target_is_taken_as_external() {
        let (trace, leaf) =
            handle_local::<ToBeside>(INNER, Destination::Composite(Composite::Inner));

        assert_eq!(
            trace,
            vec![
                Call::StateEvent(State::Beside),
                Call::CompositeEvent(Composite::Inner),
                Call::StateExit(State::Beside),
                Call::CompositeExit(Composite::Inner),
                Call::Effect(Effect::Taken),
                Call::CompositeEntry(Composite::Inner),
                Call::Effect(Effect::InnerInitial),
                Call::StateEntry(State::Deep),
            ]
        );
        assert_eq!(leaf, Some(State::Deep));
    }

    // sotu[verify illformed.local]
    #[test]
    fn containing_composite_as_the_target_is_taken_as_external() {
        let (trace, leaf) = handle_local::<ToDeep>(INNER, Destination::Composite(Composite::Outer));

        assert_eq!(
            trace,
            vec![
                Call::StateEvent(State::Deep),
                Call::CompositeEvent(Composite::Inner),
                Call::StateExit(State::Deep),
                Call::CompositeExit(Composite::Inner),
                Call::CompositeExit(Composite::Outer),
                Call::Effect(Effect::Taken),
                Call::CompositeEntry(Composite::Outer),
                Call::Effect(Effect::OuterInitial),
                Call::CompositeEntry(Composite::Inner),
                Call::Effect(Effect::InnerInitial),
                Call::StateEntry(State::Deep),
            ]
        );
        assert_eq!(leaf, Some(State::Deep));
    }
}
