//! Tests of the transitions that reach a choice in other ways than an external
//! transition from a leaf: a local or an external transition of the composite
//! state that contains the choice, an initial transition and a completion
//! transition.

use std::vec;

use super::{init, started};
use crate::machine::{
    Answer, Call, Choice, Composite, Destination, Effect, Node, Rig, RigError, Scenario, State,
};
use sotu::{Response, Target};

const IDLE: Node = Node::State(State::Idle);
const OUTER: Node = Node::Composite(Composite::Outer);

/// The initial leaf is `Deep`. The choice `InOuter` goes to `Shallow`.
struct OuterChoice;

impl Scenario for OuterChoice {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::state(State::Deep)
    }

    fn choice<E: RigError>(_choice: Choice, _performed: Option<Effect>) -> Target<Rig<Self, E>> {
        Target::state(State::Shallow).with(Effect::Chosen)
    }
}

#[test]
fn local_transition_to_a_choice_of_its_composite_state_does_not_exit_that_state() {
    let (mut machine, mut trace) = started::<OuterChoice>();

    let response = machine.handle(
        [(
            OUTER,
            Answer::LocalTransition(Destination::Choice(Choice::InOuter), Some(Effect::Taken)),
        )],
        &mut trace,
    );

    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Deep),
            Call::CompositeEvent(Composite::Inner),
            Call::CompositeEvent(Composite::Outer),
            Call::StateExit(State::Deep),
            Call::CompositeExit(Composite::Inner),
            Call::Effect(Effect::Taken),
            Call::Choice(Choice::InOuter),
            Call::Effect(Effect::Chosen),
            Call::StateEntry(State::Shallow),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Shallow));
}

#[test]
fn external_transition_to_a_choice_of_its_composite_state_exits_and_enters_that_state() {
    let (mut machine, mut trace) = started::<OuterChoice>();

    let response = machine.handle(
        [(
            OUTER,
            Answer::Transition(Destination::Choice(Choice::InOuter), Some(Effect::Taken)),
        )],
        &mut trace,
    );

    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Deep),
            Call::CompositeEvent(Composite::Inner),
            Call::CompositeEvent(Composite::Outer),
            Call::StateExit(State::Deep),
            Call::CompositeExit(Composite::Inner),
            Call::CompositeExit(Composite::Outer),
            Call::Effect(Effect::Taken),
            Call::CompositeEntry(Composite::Outer),
            Call::Choice(Choice::InOuter),
            Call::Effect(Effect::Chosen),
            Call::StateEntry(State::Shallow),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Shallow));
}

/// The initial target is the composite state `Outer`, whose initial transition
/// goes to the choice `InOuter` with the effect `OuterInitial`. The choice goes
/// to `Beside`, which is in the nested composite state `Inner`.
struct ChoiceAsInitialTarget;

impl Scenario for ChoiceAsInitialTarget {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::composite(Composite::Outer).with(Effect::Start)
    }

    fn composite_initial<E: RigError>(composite: Composite) -> Option<Target<Rig<Self, E>>> {
        match composite {
            Composite::Outer => Some(Target::choice(Choice::InOuter).with(Effect::OuterInitial)),
            _ => None,
        }
    }

    fn choice<E: RigError>(_choice: Choice, performed: Option<Effect>) -> Target<Rig<Self, E>> {
        match performed {
            Some(Effect::OuterInitial) => Target::state(State::Beside).with(Effect::Chosen),
            _ => Target::state(State::Idle),
        }
    }
}

#[test]
fn initial_transition_of_a_composite_state_can_go_to_a_choice_inside_it() {
    let (machine, trace) = init::<ChoiceAsInitialTarget>();

    assert_eq!(
        trace,
        vec![
            Call::Effect(Effect::Start),
            Call::CompositeEntry(Composite::Outer),
            Call::Effect(Effect::OuterInitial),
            Call::Choice(Choice::InOuter),
            Call::Effect(Effect::Chosen),
            Call::CompositeEntry(Composite::Inner),
            Call::StateEntry(State::Beside),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Beside));
}

/// The initial leaf is `Idle`. Its completion function goes to the choice
/// `Pick` with the effect `Taken`. The choice goes to `Shallow`.
struct CompletionToChoice;

impl Scenario for CompletionToChoice {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::state(State::Idle)
    }

    fn completion(node: Node) -> Option<Answer> {
        match node {
            IDLE => Some(Answer::Transition(
                Destination::Choice(Choice::Pick),
                Some(Effect::Taken),
            )),
            _ => None,
        }
    }

    fn choice<E: RigError>(_choice: Choice, _performed: Option<Effect>) -> Target<Rig<Self, E>> {
        Target::state(State::Shallow).with(Effect::Chosen)
    }
}

#[test]
fn completion_transition_can_go_to_a_choice() {
    let (machine, trace) = init::<CompletionToChoice>();

    assert_eq!(
        trace,
        vec![
            Call::StateEntry(State::Idle),
            Call::StateCompletion(State::Idle),
            Call::StateExit(State::Idle),
            Call::Effect(Effect::Taken),
            Call::Choice(Choice::Pick),
            Call::Effect(Effect::Chosen),
            Call::CompositeEntry(Composite::Outer),
            Call::StateEntry(State::Shallow),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Shallow));
}
