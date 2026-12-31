//! The test of a local transition of a composite state to its own history.
//!
//! The target of the transition lies in the composite state, so the composite
//! state neither exits nor enters. The transition records the composite state
//! first, so the restoration enters the leaf that was active when the
//! transition began. The test uses deep history.

use std::vec;

use super::history::{DeepHistory, IDLE, go, leave, moved, started_at};
use crate::machine::{Answer, Call, Composite, Destination, Effect, Node, State, take_records};

const BESIDE: Node = Node::State(State::Beside);
const OUTER: Node = Node::Composite(Composite::Outer);

// uml[verify sm.pseudo.history-applies-to-region]
// uml[verify sm.pseudo.history-purpose]
// sotu[verify history.record+2]
#[test]
fn local_transition_of_a_composite_state_to_its_own_history_restores_the_active_leaf() {
    let (mut machine, mut trace) = started_at::<DeepHistory>(State::Beside);
    moved(&mut machine, leave(BESIDE), &mut trace);
    moved(
        &mut machine,
        go(IDLE, Destination::State(State::Shallow)),
        &mut trace,
    );
    assert_eq!(
        take_records(),
        vec![
            (Composite::Inner, State::Beside),
            (Composite::Outer, State::Beside),
        ]
    );
    trace.clear();

    moved(
        &mut machine,
        [(
            OUTER,
            Answer::LocalTransition(Destination::History(Composite::Outer), Some(Effect::Taken)),
        )],
        &mut trace,
    );

    // `Outer` does not exit, but the history target records it with the leaf
    // `Shallow` that was active when the transition began. The restoration
    // enters this leaf and not the record `Beside` of the last exit.
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Shallow),
            Call::CompositeEvent(Composite::Outer),
            Call::StateExit(State::Shallow),
            Call::Effect(Effect::Taken),
            Call::StateEntry(State::Shallow),
        ]
    );
    assert_eq!(take_records(), vec![(Composite::Outer, State::Shallow)]);
    assert_eq!(machine.state(), Some(&State::Shallow));
}
