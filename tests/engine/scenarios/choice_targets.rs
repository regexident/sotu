//! Tests of the segment that follows a choice when it goes to the composite
//! state of the choice or to an exit point.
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

// MARK: Composite state of the choice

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

// MARK: Exit point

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
