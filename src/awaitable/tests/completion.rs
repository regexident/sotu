//! Tests of the completion events of simple states and of final states.
//!
//! A scenario gives completion functions to some states. The machine records
//! a call of a completion function only for a state that has one, so the
//! traces of the other scenarios do not change.

use std::vec;
use std::vec::Vec;

use super::rig::{
    Answer, Call, Composite, Destination, Effect, Fault, Node, Rig, RigError, Scenario, State,
};
use super::{init, started};
use super::{StateMachine, Uninitialized};
use crate::{Failed, Failure, Response, Target};

const IDLE: Node = Node::State(State::Idle);
const BESIDE: Node = Node::State(State::Beside);
const SIDE: Node = Node::Composite(Composite::Side);

/// Returns the answer of a transition to `state`.
fn to(state: State, effect: Option<Effect>) -> Answer {
    Answer::Transition(Destination::State(state), effect)
}

/// The event that moves `Beside` to `Idle`.
const BESIDE_TO_IDLE: [(Node, Answer); 1] = [(
    BESIDE,
    Answer::Transition(Destination::State(State::Idle), None),
)];

// MARK: Chain of simple states

/// The completion functions of `Idle`, `Shallow` and `Aux` link the three
/// states: `Idle` goes to `Shallow` with an effect, `Shallow` goes to `Aux`, and
/// `Aux` answers `Unhandled`.
fn chain(node: Node) -> Option<Answer> {
    match node {
        Node::State(State::Idle) => Some(to(State::Shallow, Some(Effect::Taken))),
        Node::State(State::Shallow) => Some(to(State::Aux, None)),
        Node::State(State::Aux) => Some(Answer::Unhandled),
        Node::State(_) | Node::Composite(_) => None,
    }
}

/// The initial leaf is `Beside`, which has no completion function.
struct ChainFromBeside;

impl Scenario for ChainFromBeside {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::state(State::Beside)
    }

    fn completion(node: Node) -> Option<Answer> {
        chain(node)
    }
}

/// The initial leaf is `Idle`, the start of the chain.
struct ChainFromIdle;

impl Scenario for ChainFromIdle {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::state(State::Idle)
    }

    fn completion(node: Node) -> Option<Answer> {
        chain(node)
    }
}

// uml[verify sm.trans.completion-transition]
// uml[verify sm.trans.completion-simple-state]
// uml[verify sm.trans.completion-dispatch-priority]
// uml[verify sm.trans.compound-transition-roots]
// uml[verify sm.evt.completion-event-priority]
#[test]
fn chain_of_completion_transitions_runs_in_one_handle_call() {
    let (mut machine, mut trace) = started::<ChainFromBeside>();

    let response = machine.handle(BESIDE_TO_IDLE, &mut trace);

    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Beside),
            Call::StateExit(State::Beside),
            Call::CompositeExit(Composite::Inner),
            Call::CompositeExit(Composite::Outer),
            Call::StateEntry(State::Idle),
            Call::StateCompletion(State::Idle),
            Call::StateExit(State::Idle),
            Call::Effect(Effect::Taken),
            Call::CompositeEntry(Composite::Outer),
            Call::StateEntry(State::Shallow),
            Call::StateCompletion(State::Shallow),
            Call::StateExit(State::Shallow),
            Call::CompositeExit(Composite::Outer),
            Call::CompositeEntry(Composite::Side),
            Call::StateEntry(State::Aux),
            Call::StateCompletion(State::Aux),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Aux));
    assert!(!machine.is_poisoned());
}

// uml[verify sm.trans.completion-simple-state]
// uml[verify sm.trans.completion-dispatch-priority]
#[test]
fn init_raises_the_completion_event_of_the_initial_leaf() {
    let (machine, trace) = init::<ChainFromIdle>();

    assert_eq!(
        trace,
        vec![
            Call::StateEntry(State::Idle),
            Call::StateCompletion(State::Idle),
            Call::StateExit(State::Idle),
            Call::Effect(Effect::Taken),
            Call::CompositeEntry(Composite::Outer),
            Call::StateEntry(State::Shallow),
            Call::StateCompletion(State::Shallow),
            Call::StateExit(State::Shallow),
            Call::CompositeExit(Composite::Outer),
            Call::CompositeEntry(Composite::Side),
            Call::StateEntry(State::Aux),
            Call::StateCompletion(State::Aux),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Aux));
}

// MARK: Completion function that answers `Unhandled`

/// The initial leaf is `Idle`, whose completion function answers `Unhandled`.
struct Quiet;

impl Scenario for Quiet {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::state(State::Idle)
    }

    fn completion(node: Node) -> Option<Answer> {
        (node == IDLE).then_some(Answer::Unhandled)
    }
}

// uml[verify sm.trans.completion-transition-guard]
// uml[verify sm.hier.stable-configuration]
#[test]
fn unhandled_completion_is_called_once_for_the_entry_and_not_for_internal_events() {
    let (mut machine, trace) = init::<Quiet>();

    assert_eq!(
        trace,
        vec![
            Call::StateEntry(State::Idle),
            Call::StateCompletion(State::Idle)
        ]
    );
    assert_eq!(machine.state(), Some(&State::Idle));

    for _ in 0..2 {
        let mut trace = Vec::new();

        let response = machine.handle([(IDLE, Answer::Handled)], &mut trace);

        assert!(matches!(response, Ok(Response::Consumed)), "{response:?}");
        assert_eq!(trace, vec![Call::StateEvent(State::Idle)]);
        assert_eq!(machine.state(), Some(&State::Idle));
    }
}

// uml[verify sm.trans.completion-transition-guard]
#[test]
fn completion_event_is_raised_again_after_the_state_is_entered_again() {
    let (mut machine, mut trace) = started::<Quiet>();

    let response = machine.handle([(IDLE, to(State::Idle, None))], &mut trace);

    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Idle),
            Call::StateExit(State::Idle),
            Call::StateEntry(State::Idle),
            Call::StateCompletion(State::Idle),
        ]
    );
}
