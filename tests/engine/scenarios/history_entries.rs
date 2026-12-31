//! Tests of the history that a transition records when the entry that follows
//! its target reaches a choice.
//!
//! The target of the first segment can be a composite state or a history
//! target. The initial target of a composite state, or the default history
//! target of one, can be a choice. The choice function runs after the exit of
//! the leaf, and the segment that it returns can leave a composite state that
//! the first segment kept. The step records the leaf that it exits, after the
//! exit behavior of the leaf, in each composite state with history that
//! contains it, so that this composite state has a record when it exits.

use std::vec;

use super::history::{history_of, leave, moved, started_at};
use crate::machine::{
    Answer, Call, Choice, Composite, Destination, Effect, Node, Rig, RigError, Scenario, State,
    take_records,
};
use sotu::{HistoryKind, Target};

const BESIDE: Node = Node::State(State::Beside);
const SHALLOW: Node = Node::State(State::Shallow);
const INNER: Node = Node::Composite(Composite::Inner);

/// A scenario with deep history for every composite state. Each choice goes to
/// `Idle` with the effect `Chosen`.
///
/// With `INITIAL`, the initial target of `Inner` is the choice `InInner`. With
/// `DEFAULT`, the default history target of `Inner` is this choice.
struct Entry<const INITIAL: bool, const DEFAULT: bool>;

type InitialChoice = Entry<true, false>;
type DefaultChoice = Entry<false, true>;
type NoChoice = Entry<false, false>;

impl<const INITIAL: bool, const DEFAULT: bool> Scenario for Entry<INITIAL, DEFAULT> {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::state(State::Idle)
    }

    fn composite_initial<E: RigError>(composite: Composite) -> Option<Target<Rig<Self, E>>> {
        match (INITIAL, composite) {
            (true, Composite::Inner) => Some(Target::choice(Choice::InInner)),
            _ => None,
        }
    }

    fn history(_composite: Composite) -> Option<HistoryKind> {
        Some(HistoryKind::Deep)
    }

    fn history_default<E: RigError>(composite: Composite) -> Option<Target<Rig<Self, E>>> {
        match (DEFAULT, composite) {
            (true, Composite::Inner) => Some(Target::choice(Choice::InInner)),
            _ => None,
        }
    }

    fn choice<E: RigError>(_choice: Choice, _performed: Option<Effect>) -> Target<Rig<Self, E>> {
        Target::state(State::Idle).with(Effect::Chosen)
    }
}

// uml[verify sm.pseudo.history-purpose]
// sotu[verify history.record+4]
#[test]
fn a_composite_state_whose_initial_target_is_a_choice_records_the_leaf_in_a_composite_state_that_stays()
 {
    let (mut machine, mut trace) = started_at::<InitialChoice>(State::Beside);

    moved(
        &mut machine,
        [(
            BESIDE,
            Answer::Transition(
                Destination::Composite(Composite::Inner),
                Some(Effect::Taken),
            ),
        )],
        &mut trace,
    );

    // The first segment exits `Inner` and keeps `Outer`. The initial target of
    // `Inner` is a choice that leaves both. The leaf is exited when the choice
    // function runs.
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Beside),
            Call::StateExit(State::Beside),
            Call::CompositeExit(Composite::Inner),
            Call::Effect(Effect::Taken),
            Call::CompositeEntry(Composite::Inner),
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

    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Idle),
            Call::StateExit(State::Idle),
            Call::Effect(Effect::Taken),
            Call::CompositeEntry(Composite::Outer),
            Call::CompositeEntry(Composite::Inner),
            Call::StateEntry(State::Beside),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Beside));
}

// uml[verify sm.pseudo.history-purpose]
// sotu[verify history.record+4]
#[test]
fn a_history_target_whose_default_history_target_is_a_choice_records_the_leaf_in_a_composite_state_that_stays()
 {
    let (mut machine, mut trace) = started_at::<DefaultChoice>(State::Over);

    moved(
        &mut machine,
        [(
            INNER,
            Answer::Transition(Destination::History(Composite::Inner), Some(Effect::Taken)),
        )],
        &mut trace,
    );

    // The leaf is a final state directly in `Inner`, so the restoration enters
    // the default history target, which is the choice. The first segment keeps
    // `Outer`, and the choice leaves it.
    assert_eq!(
        trace,
        vec![
            Call::CompositeEvent(Composite::Inner),
            Call::CompositeExit(Composite::Inner),
            Call::Effect(Effect::Taken),
            Call::CompositeEntry(Composite::Inner),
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
            (Composite::Inner, State::Over),
            (Composite::Outer, State::Over),
        ]
    );
    trace.clear();

    moved(&mut machine, history_of(Composite::Outer), &mut trace);

    // Deep history enters the composite state of a recorded final state below
    // `Outer` by default.
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Idle),
            Call::StateExit(State::Idle),
            Call::Effect(Effect::Taken),
            Call::CompositeEntry(Composite::Outer),
            Call::CompositeEntry(Composite::Inner),
            Call::Effect(Effect::InnerInitial),
            Call::StateEntry(State::Deep),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Deep));
}

// sotu[verify history.record+4]
#[test]
fn a_history_target_of_another_composite_state_whose_default_entry_reaches_a_choice_records_the_leaf()
 {
    let (mut machine, mut trace) = started_at::<DefaultChoice>(State::Shallow);

    moved(
        &mut machine,
        [(
            SHALLOW,
            Answer::Transition(Destination::History(Composite::Inner), Some(Effect::Taken)),
        )],
        &mut trace,
    );

    // The slot of `Inner` is empty, and the default entry of `Inner` reaches
    // the choice, so `Outer` records the leaf before the choice leaves it.
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Shallow),
            Call::StateExit(State::Shallow),
            Call::Effect(Effect::Taken),
            Call::CompositeEntry(Composite::Inner),
            Call::Choice(Choice::InInner),
            Call::CompositeExit(Composite::Inner),
            Call::CompositeExit(Composite::Outer),
            Call::Effect(Effect::Chosen),
            Call::StateEntry(State::Idle),
        ]
    );
    assert_eq!(take_records(), vec![(Composite::Outer, State::Shallow)]);
    trace.clear();

    moved(&mut machine, history_of(Composite::Outer), &mut trace);

    assert_eq!(machine.state(), Some(&State::Shallow));
}

/// A scenario with shallow history for every composite state. The initial
/// target of `Inner` is the choice `InInner`, which goes to `Idle` with the
/// effect `Chosen`.
struct ShallowAbove;

impl Scenario for ShallowAbove {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::state(State::Idle)
    }

    fn composite_initial<E: RigError>(composite: Composite) -> Option<Target<Rig<Self, E>>> {
        (composite == Composite::Inner).then(|| Target::choice(Choice::InInner))
    }

    fn history(_composite: Composite) -> Option<HistoryKind> {
        Some(HistoryKind::Shallow)
    }

    fn choice<E: RigError>(_choice: Choice, _performed: Option<Effect>) -> Target<Rig<Self, E>> {
        Target::state(State::Idle).with(Effect::Chosen)
    }
}

// uml[verify sm.pseudo.history-purpose]
// sotu[verify history.record+4]
#[test]
fn a_restore_that_leaves_its_composite_state_before_a_new_leaf_keeps_the_record() {
    let (mut machine, mut trace) = started_at::<ShallowAbove>(State::Deep);

    moved(&mut machine, leave(Node::State(State::Deep)), &mut trace);
    take_records();
    trace.clear();

    // Each restore enters `Inner` by default, and the choice leaves `Outer`.
    // The second restore finds the record of the first exit again.
    for _ in 0..2 {
        moved(&mut machine, history_of(Composite::Outer), &mut trace);

        assert_eq!(
            trace,
            vec![
                Call::StateEvent(State::Idle),
                Call::StateExit(State::Idle),
                Call::Effect(Effect::Taken),
                Call::CompositeEntry(Composite::Outer),
                Call::CompositeEntry(Composite::Inner),
                Call::Choice(Choice::InInner),
                Call::CompositeExit(Composite::Inner),
                Call::CompositeExit(Composite::Outer),
                Call::Effect(Effect::Chosen),
                Call::StateEntry(State::Idle),
            ]
        );
        // The choice leaves `Outer` with no new leaf inside it, and the
        // restore did not record the leaf again.
        assert_eq!(take_records(), vec![]);
        trace.clear();
    }
}

#[test]
fn a_composite_state_whose_entry_reaches_no_choice_records_only_the_composite_states_that_exit() {
    let (mut machine, mut trace) = started_at::<NoChoice>(State::Beside);

    moved(
        &mut machine,
        [(
            BESIDE,
            Answer::Transition(
                Destination::Composite(Composite::Inner),
                Some(Effect::Taken),
            ),
        )],
        &mut trace,
    );

    // `Outer` stays active, and no choice follows, so it makes no record.
    assert_eq!(machine.state(), Some(&State::Deep));
    assert_eq!(take_records(), vec![(Composite::Inner, State::Beside)]);
}

#[test]
fn a_history_target_that_restores_the_leaf_records_only_the_boundary_whatever_its_default_is() {
    let (mut machine, mut trace) = started_at::<DefaultChoice>(State::Beside);

    moved(
        &mut machine,
        [(
            BESIDE,
            Answer::Transition(Destination::History(Composite::Inner), Some(Effect::Taken)),
        )],
        &mut trace,
    );

    // The default history target of `Inner` is a choice, but the restoration
    // enters the recorded leaf and does not use it.
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Beside),
            Call::StateExit(State::Beside),
            Call::Effect(Effect::Taken),
            Call::StateEntry(State::Beside),
        ]
    );
    assert_eq!(take_records(), vec![(Composite::Inner, State::Beside)]);
    assert_eq!(machine.state(), Some(&State::Beside));
}
