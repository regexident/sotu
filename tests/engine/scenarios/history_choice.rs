//! Tests of the history that a transition records when it goes through a
//! choice.
//!
//! The choice function runs after the exit of the leaf, so the leaf does not
//! exist when the choice has left composite states. A step to a choice records
//! the leaf that was active when the step began in each composite state with
//! history that contains it, before the exit behavior of the leaf runs.

use std::vec;

use super::history::{history_of, moved, started_at};
use crate::machine::{
    Answer, Call, Choice, Composite, Destination, Effect, Node, Rig, RigError, Scenario, State,
    take_records,
};
use sotu::{HistoryKind, Target};

const BESIDE: Node = Node::State(State::Beside);

/// A scenario with deep history for every composite state. The choice
/// `InOuter` goes to `Shallow`, and each other choice goes to `Idle`. Both
/// carry the effect `Chosen`.
struct ThroughChoice;

impl Scenario for ThroughChoice {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::state(State::Idle)
    }

    fn history(_composite: Composite) -> Option<HistoryKind> {
        Some(HistoryKind::Deep)
    }

    fn choice<E: RigError>(choice: Choice, _performed: Option<Effect>) -> Target<Rig<Self, E>> {
        match choice {
            Choice::InOuter => Target::state(State::Shallow).with(Effect::Chosen),
            _ => Target::state(State::Idle).with(Effect::Chosen),
        }
    }
}

// uml[verify sm.pseudo.history-purpose]
// sotu[verify history.record+1]
#[test]
fn a_transition_through_a_choice_records_the_leaf_in_each_composite_state_that_it_exits() {
    let (mut machine, mut trace) = started_at::<ThroughChoice>(State::Beside);

    moved(
        &mut machine,
        [(
            BESIDE,
            Answer::Transition(Destination::Choice(Choice::Pick), Some(Effect::Taken)),
        )],
        &mut trace,
    );

    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Beside),
            Call::StateExit(State::Beside),
            Call::CompositeExit(Composite::Inner),
            Call::CompositeExit(Composite::Outer),
            Call::Effect(Effect::Taken),
            Call::Choice(Choice::Pick),
            Call::Effect(Effect::Chosen),
            Call::StateEntry(State::Idle),
        ]
    );
    assert_eq!(
        take_records(),
        vec![
            (Composite::Inner, State::Beside),
            (Composite::Outer, State::Beside),
        ]
    );
    trace.clear();

    moved(&mut machine, history_of(Composite::Outer), &mut trace);

    assert_eq!(machine.state(), Some(&State::Beside));
}

// uml[verify sm.pseudo.history-purpose]
// sotu[verify history.record+1]
#[test]
fn a_choice_that_leaves_composite_states_after_the_exit_of_the_leaf_records_the_leaf_in_each() {
    let (mut machine, mut trace) = started_at::<ThroughChoice>(State::Beside);

    moved(
        &mut machine,
        [(
            BESIDE,
            Answer::Transition(Destination::Choice(Choice::InInner), Some(Effect::Taken)),
        )],
        &mut trace,
    );

    // The choice lies in `Inner`, so the choice function runs before the exit
    // of `Inner` and `Outer`. The leaf is already exited at that time.
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Beside),
            Call::StateExit(State::Beside),
            Call::Effect(Effect::Taken),
            Call::Choice(Choice::InInner),
            Call::CompositeExit(Composite::Inner),
            Call::CompositeExit(Composite::Outer),
            Call::Effect(Effect::Chosen),
            Call::StateEntry(State::Idle),
        ]
    );
    assert_eq!(
        take_records(),
        vec![
            (Composite::Inner, State::Beside),
            (Composite::Outer, State::Beside),
        ]
    );
    trace.clear();

    moved(&mut machine, history_of(Composite::Outer), &mut trace);

    assert_eq!(machine.state(), Some(&State::Beside));
}

// sotu[verify history.record+1]
#[test]
fn a_transition_through_a_choice_records_the_leaf_in_a_composite_state_that_stays_active() {
    let (mut machine, mut trace) = started_at::<ThroughChoice>(State::Beside);

    moved(
        &mut machine,
        [(
            BESIDE,
            Answer::Transition(Destination::Choice(Choice::InOuter), Some(Effect::Taken)),
        )],
        &mut trace,
    );

    // The choice returns `Shallow`, which lies in `Outer`, so `Outer` stays
    // active. The step recorded it before the choice function ran.
    assert_eq!(machine.state(), Some(&State::Shallow));
    assert_eq!(
        take_records(),
        vec![
            (Composite::Inner, State::Beside),
            (Composite::Outer, State::Beside),
        ]
    );
}
