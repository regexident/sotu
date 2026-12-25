//! Test of a local transition of a composite state to a choice in its region,
//! while the active leaf is in a nested composite state.

use std::vec;

use super::started;
use crate::machine::{
    Answer, Call, Choice, Composite, Destination, Effect, Node, Rig, RigError, Scenario, State,
};
use sotu::{Response, Target};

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
