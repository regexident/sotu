//! Tests of transitions to vertices that the engine cannot enter.
//!
//! A debug build asserts. A release build runs the exit behaviors and the
//! effect and then ends the transition, except for a history target, which it
//! enters by default.

#[cfg(not(debug_assertions))]
use super::rig::Call;
use super::rig::{Answer, Composite, Destination, Effect, Node, State, ToDeep, ToIdle};
use super::started;
#[cfg(not(debug_assertions))]
use crate::Response;
#[cfg(not(debug_assertions))]
use std::vec;

/// Defines the debug and the release test of a transition to `destination`
/// from the leaf that the scenario starts in.
macro_rules! unsupported_vertex {
    ($name:ident, $scenario:ty, $source:expr, $destination:expr, $release_trace:expr, $release_state:expr) => {
        mod $name {
            use super::*;

            const SCRIPT: [(Node, Answer); 1] = [(
                $source,
                Answer::Transition($destination, Some(Effect::Taken)),
            )];

            #[cfg(debug_assertions)]
            #[test]
            #[should_panic(expected = "cannot enter")]
            fn transition_asserts_in_a_debug_build() {
                let (mut machine, mut trace) = started::<$scenario>();

                let _ = machine.handle(SCRIPT, &mut trace);
            }

            #[cfg(not(debug_assertions))]
            #[test]
            fn transition_ends_in_a_release_build() {
                let expected: Option<&State> = $release_state;
                let (mut machine, mut trace) = started::<$scenario>();

                let response = machine.handle(SCRIPT, &mut trace);

                assert!(
                    matches!(response, Ok(Response::Transitioned)),
                    "{response:?}"
                );
                assert_eq!(trace, $release_trace);
                assert_eq!(machine.state(), expected);
                assert_eq!(machine.is_poisoned(), expected.is_none());
            }
        }
    };
}

const IDLE: Node = Node::State(State::Idle);
const DEEP: Node = Node::State(State::Deep);

unsupported_vertex!(
    submachine_state,
    ToIdle,
    IDLE,
    Destination::State(State::Docked),
    vec![
        Call::StateEvent(State::Idle),
        Call::StateExit(State::Idle),
        Call::Effect(Effect::Taken),
    ],
    None
);
unsupported_vertex!(
    choice,
    ToIdle,
    IDLE,
    Destination::Choice,
    vec![
        Call::StateEvent(State::Idle),
        Call::StateExit(State::Idle),
        Call::Effect(Effect::Taken),
    ],
    None
);
unsupported_vertex!(
    terminate,
    ToIdle,
    IDLE,
    Destination::Terminate,
    vec![
        Call::StateEvent(State::Idle),
        Call::StateExit(State::Idle),
        Call::Effect(Effect::Taken),
    ],
    None
);
unsupported_vertex!(
    exit_point,
    ToDeep,
    DEEP,
    Destination::Exit,
    vec![
        Call::StateEvent(State::Deep),
        Call::StateExit(State::Deep),
        Call::CompositeExit(Composite::Inner),
        Call::CompositeExit(Composite::Outer),
        Call::Effect(Effect::Taken),
    ],
    None
);
unsupported_vertex!(
    history,
    ToIdle,
    IDLE,
    Destination::History(Composite::Outer),
    vec![
        Call::StateEvent(State::Idle),
        Call::StateExit(State::Idle),
        Call::Effect(Effect::Taken),
        Call::CompositeEntry(Composite::Outer),
        Call::Effect(Effect::OuterInitial),
        Call::CompositeEntry(Composite::Inner),
        Call::Effect(Effect::InnerInitial),
        Call::StateEntry(State::Deep),
    ],
    Some(&State::Deep)
);
