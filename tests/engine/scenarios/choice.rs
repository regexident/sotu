//! Tests of the transitions that go to a choice.
//!
//! A choice is resolved when the transition reaches it. The traces show that
//! the choice function runs after the exits and the effect of the segment that
//! led to the choice, and that the returned segment runs with the choice as its
//! source. A segment can go to another choice, so a chain of choices is one
//! transition.

use std::vec;

use super::started;
use crate::machine::{
    Answer, Call, Choice, Composite, Destination, Effect, Node, Rig, RigError, Scenario, State,
};
use sotu::{Response, Target};

const DEEP: Node = Node::State(State::Deep);
const IDLE: Node = Node::State(State::Idle);

/// The answer of a leaf that takes a transition with the effect `Taken` to
/// the choice `choice`.
const fn to_choice(choice: Choice) -> Answer {
    Answer::Transition(Destination::Choice(choice), Some(Effect::Taken))
}

// MARK: Segments inside and outside of the composite state of the choice

/// The initial leaf is `Deep`. The choice `InInner` goes to `Beside`, which is
/// in the same composite state as the choice.
struct StaysInside;

impl Scenario for StaysInside {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::state(State::Deep)
    }

    fn choice<E: RigError>(_choice: Choice, _performed: Option<Effect>) -> Target<Rig<Self, E>> {
        Target::state(State::Beside).with(Effect::Chosen)
    }
}

// sotu[verify vp.branch-selection]
// uml[verify sm.trans.guard-evaluation-time]
#[test]
fn choice_in_a_composite_state_continues_inside_it_without_the_behaviors_of_the_composite_state() {
    let (mut machine, mut trace) = started::<StaysInside>();

    let response = machine.handle([(DEEP, to_choice(Choice::InInner))], &mut trace);

    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    // The handler of `Deep` ran before any exit. The choice function ran
    // after the exit of `Deep` and after the first effect. The second effect
    // ran after the choice function. `Inner` and `Outer` ran no behavior.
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

/// The initial leaf is `Deep`. The choice `InInner` goes to `Shallow`, which is
/// outside the composite state of the choice.
struct LeavesInner;

impl Scenario for LeavesInner {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::state(State::Deep)
    }

    fn choice<E: RigError>(_choice: Choice, _performed: Option<Effect>) -> Target<Rig<Self, E>> {
        Target::state(State::Shallow).with(Effect::Chosen)
    }
}

// uml[verify sm.pseudo.choice-dynamic-guards]
#[test]
fn choice_that_leaves_its_composite_state_exits_it_after_the_choice_function_and_before_the_effect()
{
    let (mut machine, mut trace) = started::<LeavesInner>();

    let response = machine.handle([(DEEP, to_choice(Choice::InInner))], &mut trace);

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
            Call::StateEntry(State::Shallow),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Shallow));
}

// MARK: Data that the effect changed

/// The initial leaf is `Idle`. The choice `Pick` goes to `Aux` if it sees the
/// effect `Taken`, and to `Shallow` otherwise.
struct BranchesOnData;

impl Scenario for BranchesOnData {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::state(State::Idle)
    }

    fn choice<E: RigError>(_choice: Choice, performed: Option<Effect>) -> Target<Rig<Self, E>> {
        match performed {
            Some(Effect::Taken) => Target::state(State::Aux),
            _ => Target::state(State::Shallow),
        }
    }
}

// sotu[verify vp.branch-selection]
// uml[verify sm.pseudo.choice-dynamic-guards]
#[test]
fn choice_function_picks_its_branch_from_the_data_that_the_incoming_effect_changed() {
    let (mut taken_machine, mut taken_trace) = started::<BranchesOnData>();
    let (mut chosen_machine, mut chosen_trace) = started::<BranchesOnData>();

    let taken = taken_machine.handle([(IDLE, to_choice(Choice::Pick))], &mut taken_trace);
    let chosen = chosen_machine.handle(
        [(
            IDLE,
            Answer::Transition(Destination::Choice(Choice::Pick), Some(Effect::Chosen)),
        )],
        &mut chosen_trace,
    );

    assert!(matches!(taken, Ok(Response::Transitioned)), "{taken:?}");
    assert!(matches!(chosen, Ok(Response::Transitioned)), "{chosen:?}");
    assert_eq!(
        taken_trace,
        vec![
            Call::StateEvent(State::Idle),
            Call::StateExit(State::Idle),
            Call::Effect(Effect::Taken),
            Call::Choice(Choice::Pick),
            Call::CompositeEntry(Composite::Side),
            Call::StateEntry(State::Aux),
        ]
    );
    assert_eq!(
        chosen_trace,
        vec![
            Call::StateEvent(State::Idle),
            Call::StateExit(State::Idle),
            Call::Effect(Effect::Chosen),
            Call::Choice(Choice::Pick),
            Call::CompositeEntry(Composite::Outer),
            Call::StateEntry(State::Shallow),
        ]
    );
    assert_eq!(taken_machine.state(), Some(&State::Aux));
    assert_eq!(chosen_machine.state(), Some(&State::Shallow));
}

// MARK: Chain of choices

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
