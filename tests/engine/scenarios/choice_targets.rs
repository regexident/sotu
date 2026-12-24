//! Tests of the segment that follows a choice when it leaves the composite
//! state of the choice, goes to an exit point or goes to the terminate
//! pseudostate.
//!
//! The segment after a choice has the choice as its source. Its boundary
//! decides which composite states the engine exits before the effect of the
//! segment. The traces show these exits and the order of effects and choice
//! functions.

use std::vec;

use super::started;
use crate::machine::{
    Answer, Call, Choice, Composite, Destination, Effect, ExitPoint, Node, Rig, RigError, Scenario,
    State,
};
use sotu::{Response, Target, Termination};

const DEEP: Node = Node::State(State::Deep);

/// The event that moves `Deep` to the choice `InInner` with the effect `Taken`.
const DEEP_TO_INNER_CHOICE: [(Node, Answer); 1] = [(
    DEEP,
    Answer::Transition(Destination::Choice(Choice::InInner), Some(Effect::Taken)),
)];

// MARK: Segments that leave the composite state of the choice

/// The initial leaf is `Deep`. The choice `InInner` goes to the composite state
/// `Inner` that contains the choice.
struct ReentersInner;

impl Scenario for ReentersInner {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::state(State::Deep)
    }

    fn choice<E: RigError>(_choice: Choice, _performed: Option<Effect>) -> Target<Rig<Self, E>> {
        Target::composite(Composite::Inner).with(Effect::Chosen)
    }
}

#[test]
fn choice_that_returns_its_composite_state_exits_and_enters_it_again() {
    let (mut machine, mut trace) = started::<ReentersInner>();

    let response = machine.handle(DEEP_TO_INNER_CHOICE, &mut trace);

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
            Call::CompositeEntry(Composite::Inner),
            Call::Effect(Effect::InnerInitial),
            Call::StateEntry(State::Deep),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Deep));
}

/// The initial leaf is `Deep`. The choice `InInner` goes to `Idle`, which is
/// in the top region.
struct LeavesOuter;

impl Scenario for LeavesOuter {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::state(State::Deep)
    }

    fn choice<E: RigError>(_choice: Choice, _performed: Option<Effect>) -> Target<Rig<Self, E>> {
        Target::state(State::Idle).with(Effect::Chosen)
    }
}

#[test]
fn choice_that_leaves_two_composite_states_exits_them_innermost_first_before_the_effect() {
    let (mut machine, mut trace) = started::<LeavesOuter>();

    let response = machine.handle(DEEP_TO_INNER_CHOICE, &mut trace);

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
            Call::CompositeExit(Composite::Outer),
            Call::Effect(Effect::Chosen),
            Call::StateEntry(State::Idle),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Idle));
}

// MARK: Exit point and terminate

/// The initial leaf is `Deep`. The choice `InInner` goes to the exit point.
struct ExitsMachine;

impl Scenario for ExitsMachine {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::state(State::Deep)
    }

    fn choice<E: RigError>(_choice: Choice, _performed: Option<Effect>) -> Target<Rig<Self, E>> {
        Target::exit(ExitPoint::Leave).with(Effect::Chosen)
    }
}

// sotu[verify root.exit-point]
#[test]
fn choice_that_returns_an_exit_point_exits_the_remaining_states_before_the_effect() {
    let (mut machine, mut trace) = started::<ExitsMachine>();

    let response = machine.handle(DEEP_TO_INNER_CHOICE, &mut trace);

    assert!(matches!(response, Ok(Response::Terminated)), "{response:?}");
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Deep),
            Call::StateExit(State::Deep),
            Call::Effect(Effect::Taken),
            Call::Choice(Choice::InInner),
            Call::CompositeExit(Composite::Inner),
            Call::CompositeExit(Composite::Outer),
            Call::Effect(Effect::Chosen),
        ]
    );
    assert!(
        matches!(
            machine.termination(),
            Some(Termination::Exited(ExitPoint::Leave))
        ),
        "{:?}",
        machine.termination()
    );
    assert_eq!(machine.state(), None);
    assert!(!machine.is_poisoned());
}

/// The initial leaf is `Deep`. The choice `InInner` goes to the terminate
/// pseudostate.
struct TerminatesMachine;

impl Scenario for TerminatesMachine {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::state(State::Deep)
    }

    fn choice<E: RigError>(_choice: Choice, _performed: Option<Effect>) -> Target<Rig<Self, E>> {
        Target::terminate().with(Effect::Chosen)
    }
}

// uml[verify sm.pseudo.terminate-ends-machine]
#[test]
fn choice_that_returns_terminate_runs_the_effect_and_exits_no_further_state() {
    let (mut machine, mut trace) = started::<TerminatesMachine>();

    let response = machine.handle(DEEP_TO_INNER_CHOICE, &mut trace);

    assert!(matches!(response, Ok(Response::Terminated)), "{response:?}");
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Deep),
            Call::StateExit(State::Deep),
            Call::Effect(Effect::Taken),
            Call::Choice(Choice::InInner),
            Call::Effect(Effect::Chosen),
        ]
    );
    assert!(
        matches!(machine.termination(), Some(Termination::Terminated)),
        "{:?}",
        machine.termination()
    );
    assert_eq!(machine.state(), None);
    assert!(!machine.is_poisoned());
}
