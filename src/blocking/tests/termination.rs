//! Tests of the three ways in which a root machine ends: a final state in the
//! top region, an exit point and the terminate pseudostate.
//!
//! Each test checks the trace, the response, the termination and the
//! configuration. A terminated machine has no state and is not poisoned.

use std::vec;

use super::rig::{
    Answer, Call, Composite, Destination, Effect, Node, Rig, RigError, Scenario, State, ToDeep,
};
use super::{init, started};
use crate::{Response, Target, Termination};

const IDLE: Node = Node::State(State::Idle);
const DEEP: Node = Node::State(State::Deep);

// MARK: Final state in the top region

// uml[verify sm.trans.termination-on-completion]
// uml[verify sm.core.stable-vertices]
// uml[verify sm.meta.final-state-no-exit-behavior]
#[test]
fn transition_from_a_nested_leaf_to_a_top_level_final_state_completes_the_machine() {
    let (mut machine, mut trace) = started::<ToDeep>();

    let response = machine.handle(
        [(
            DEEP,
            Answer::Transition(Destination::State(State::Done), Some(Effect::Taken)),
        )],
        &mut trace,
    );

    assert!(matches!(response, Ok(Response::Terminated)), "{response:?}");
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Deep),
            Call::StateExit(State::Deep),
            Call::CompositeExit(Composite::Inner),
            Call::CompositeExit(Composite::Outer),
            Call::Effect(Effect::Taken),
        ]
    );
    assert!(
        matches!(machine.termination(), Some(Termination::Completed)),
        "{:?}",
        machine.termination()
    );
    assert_eq!(machine.state(), None);
    assert!(!machine.is_poisoned());
}

/// The initial leaf is `Idle`. Its completion function goes to the final state
/// `Done`.
struct IdleCompletesToDone;

impl Scenario for IdleCompletesToDone {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::state(State::Idle)
    }

    fn completion(node: Node) -> Option<Answer> {
        (node == IDLE).then_some(Answer::Transition(Destination::State(State::Done), None))
    }
}

// uml[verify sm.trans.termination-on-completion]
// uml[verify sm.trans.completion-simple-state]
#[test]
fn completion_transition_to_a_top_level_final_state_completes_the_machine_in_init() {
    let (machine, trace) = init::<IdleCompletesToDone>();

    assert_eq!(
        trace,
        vec![
            Call::StateEntry(State::Idle),
            Call::StateCompletion(State::Idle),
            Call::StateExit(State::Idle),
        ]
    );
    assert!(
        matches!(machine.termination(), Some(Termination::Completed)),
        "{:?}",
        machine.termination()
    );
    assert_eq!(machine.state(), None);
    assert!(!machine.is_poisoned());
}
