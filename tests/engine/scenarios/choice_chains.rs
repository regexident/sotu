//! Tests of chains of choices and of the entry of composite states below a
//! choice.
//!
//! A choice function returns the next segment of the transition. A segment can
//! go to another choice, so a chain of choices is one transition. Each choice
//! function runs after the effect of the segment that led to it.

use std::vec;

use super::started;
use crate::machine::{
    Answer, Call, Choice, Composite, Destination, Effect, Node, Rig, RigError, Scenario, State,
};
use sotu::{Response, Target};

const DEEP: Node = Node::State(State::Deep);
const IDLE: Node = Node::State(State::Idle);

/// The initial leaf is `Idle`. The choice `Pick` goes to the choice `Then` with
/// the effect `Chosen`. The choice `Then` goes to `Shallow` if it sees the
/// effect `Chosen`, and to `Aux` otherwise.
struct TwoChoices;

impl Scenario for TwoChoices {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::state(State::Idle)
    }

    fn choice<E: RigError>(choice: Choice, performed: Option<Effect>) -> Target<Rig<Self, E>> {
        match (choice, performed) {
            (Choice::Pick, _) => Target::choice(Choice::Then).with(Effect::Chosen),
            (_, Some(Effect::Chosen)) => Target::state(State::Shallow).with(Effect::Chained),
            _ => Target::state(State::Aux).with(Effect::Chained),
        }
    }
}

#[test]
fn chained_choices_run_in_order_each_after_the_preceding_effect() {
    let (mut machine, mut trace) = started::<TwoChoices>();

    let response = machine.handle(
        [(
            IDLE,
            Answer::Transition(Destination::Choice(Choice::Pick), Some(Effect::Taken)),
        )],
        &mut trace,
    );

    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    // The second choice function goes to `Shallow`, so it saw the effect of
    // the transition to it, which is `Chosen`.
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Idle),
            Call::StateExit(State::Idle),
            Call::Effect(Effect::Taken),
            Call::Choice(Choice::Pick),
            Call::Effect(Effect::Chosen),
            Call::Choice(Choice::Then),
            Call::Effect(Effect::Chained),
            Call::CompositeEntry(Composite::Outer),
            Call::StateEntry(State::Shallow),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Shallow));
}

/// The initial leaf is `Deep`. The choice `InInner` goes to the choice
/// `InOuter`, which goes to `Shallow`. The choices are in nested composite
/// states.
struct NestedChoices;

impl Scenario for NestedChoices {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::state(State::Deep)
    }

    fn choice<E: RigError>(choice: Choice, _performed: Option<Effect>) -> Target<Rig<Self, E>> {
        match choice {
            Choice::InInner => Target::choice(Choice::InOuter).with(Effect::Chosen),
            _ => Target::state(State::Shallow).with(Effect::Chained),
        }
    }
}

#[test]
fn chained_choice_in_a_containing_composite_state_exits_only_the_inner_one() {
    let (mut machine, mut trace) = started::<NestedChoices>();

    let response = machine.handle(
        [(
            DEEP,
            Answer::Transition(Destination::Choice(Choice::InInner), Some(Effect::Taken)),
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
            Call::StateExit(State::Deep),
            Call::Effect(Effect::Taken),
            Call::Choice(Choice::InInner),
            Call::CompositeExit(Composite::Inner),
            Call::Effect(Effect::Chosen),
            Call::Choice(Choice::InOuter),
            Call::Effect(Effect::Chained),
            Call::StateEntry(State::Shallow),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Shallow));
}

/// The initial leaf is `Idle`. The choice `Pick` goes to the nested composite
/// state `Inner`.
struct EntersNested;

impl Scenario for EntersNested {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::state(State::Idle)
    }

    fn choice<E: RigError>(_choice: Choice, _performed: Option<Effect>) -> Target<Rig<Self, E>> {
        Target::composite(Composite::Inner).with(Effect::Chosen)
    }
}

#[test]
fn choice_that_returns_a_nested_composite_state_enters_its_parent_first() {
    let (mut machine, mut trace) = started::<EntersNested>();

    let response = machine.handle(
        [(
            IDLE,
            Answer::Transition(Destination::Choice(Choice::Pick), None),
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
            Call::StateEvent(State::Idle),
            Call::StateExit(State::Idle),
            Call::Choice(Choice::Pick),
            Call::Effect(Effect::Chosen),
            Call::CompositeEntry(Composite::Outer),
            Call::CompositeEntry(Composite::Inner),
            Call::Effect(Effect::InnerInitial),
            Call::StateEntry(State::Deep),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Deep));
}
