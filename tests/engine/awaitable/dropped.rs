//! Tests of a step whose future the caller drops before the step is complete.
//!
//! These tests poll the futures of the wrappers by hand and drop them after a
//! chosen number of polls. Each behavior call of a test machine suspends
//! once, so poll number `n` of a step ends in the suspension of the `n`th call
//! of the step. A call is in the trace from the moment it starts. The call that
//! is suspended when the future drops is therefore the last entry of the trace,
//! and the engine calls no behavior after it.

use std::rc::Rc;
use std::vec;
use std::vec::Vec;

use sotu::Never;
use sotu::awaitable::{StateMachine, Uninitialized};

use super::pending::set_suspensions;
use crate::common::{assert_poisoned, drop_after};
use crate::machine::chain::{Leaf, Log, Probe, nested};
use crate::machine::counter::{self, Counter, Record};
use crate::machine::data::{Input, Phase, Tally};
use crate::machine::{
    Answer, Call, Composite, Destination, Effect, Node, Rig, State, ToDeep, take_emptied,
};

type Machine = StateMachine<Rig<ToDeep, Never>>;

/// The event that moves `Shallow` to `Aux` in the other composite state. The
/// step has the six calls of `SHALLOW_TO_AUX_CALLS`.
fn shallow_to_aux() -> [(Node, Answer); 1] {
    [(
        Node::State(State::Shallow),
        Answer::Transition(Destination::State(State::Aux), Some(Effect::Taken)),
    )]
}

/// The calls of the step of `shallow_to_aux`, in order: the handler, the two
/// exit behaviors, the effect and the two entry behaviors.
const SHALLOW_TO_AUX_CALLS: [Call; 6] = [
    Call::StateEvent(State::Shallow),
    Call::StateExit(State::Shallow),
    Call::CompositeExit(Composite::Outer),
    Call::Effect(Effect::Taken),
    Call::CompositeEntry(Composite::Side),
    Call::StateEntry(State::Aux),
];

/// Returns a machine in `Shallow` with an empty trace. The machine ran no
/// behavior.
fn started_in_shallow() -> (Machine, Vec<Call>) {
    let machine = Uninitialized::new(Rig::new()).resume(State::Shallow);

    (machine, Vec::new())
}

// MARK: Dropped `handle`

// sotu[verify lifecycle.poison]
#[test]
fn dropping_handle_at_each_suspension_point_poisons_the_machine() {
    // After `polls` polls, the step has started the first `polls` calls. The
    // first call is the handler, which is a suspension point of the selection.
    for polls in 1..=SHALLOW_TO_AUX_CALLS.len() {
        let (mut machine, mut trace) = started_in_shallow();

        set_suspensions(1);
        drop_after(machine.handle(shallow_to_aux(), &mut trace), polls);

        assert_poisoned(&machine);
        assert_eq!(
            trace,
            SHALLOW_TO_AUX_CALLS[..polls],
            "the step dropped after {polls} polls"
        );
    }
}

// sotu[verify history.record+4]
// sotu[verify lifecycle.end]
#[test]
fn dropping_handle_empties_the_slots_that_the_step_filled() {
    for polls in 1..=SHALLOW_TO_AUX_CALLS.len() {
        let (mut machine, mut trace) = started_in_shallow();

        drop(take_emptied());
        set_suspensions(1);
        drop_after(machine.handle(shallow_to_aux(), &mut trace), polls);

        // The first poll ends in the handler and the second one in the exit
        // behavior of `Shallow`. The step makes the record of `Outer` after
        // this exit behavior, so only a later drop finds it in its slot.
        let expected = if polls <= 2 {
            vec![]
        } else {
            vec![(Composite::Outer, State::Shallow)]
        };

        assert_poisoned(&machine);
        // The machine is still alive, so the end of the run emptied the slot.
        assert_eq!(
            take_emptied(),
            expected,
            "the step dropped after {polls} polls"
        );
    }
}

// MARK: Dropped step that holds a target

#[test]
fn a_dropped_step_drops_the_target_that_it_did_not_enter_before_the_leaf() {
    let log = counter::Log::default();
    let tally = Tally {
        log: Rc::clone(&log),
    };
    let mut machine = Uninitialized::new(tally).resume(Phase::Counting(Counter::new(3, &log)));

    // The first poll ends in the handler and the second one in the exit
    // behavior of `Counting`. The step then holds the target of the handler.
    set_suspensions(1);
    drop_after(machine.handle(Input::Start(5), &mut ()), 2);

    assert_poisoned(&machine);
    assert_eq!(
        *log.borrow(),
        [Record::Event(3), Record::Dropped(5), Record::Dropped(3)]
    );
}

// MARK: Dropped step of a chain of submachines

#[test]
fn a_dropped_step_drops_the_chain_of_a_field_innermost_first_and_the_leaf_last() {
    let log = Log::default();
    let level = nested(&log, &["middle", "bottom"]);
    let mut machine = Uninitialized::new(level).resume(Leaf::Nested(Probe::new("root", &log)));

    // The handler of the innermost child is the first call of the step, and it
    // suspends.
    set_suspensions(1);
    drop_after(machine.handle((), &mut ()), 1);

    assert_eq!(*log.borrow(), ["bottom", "middle", "root"]);
    assert!(machine.is_poisoned());
    assert_eq!(machine.active_below(), 0);
}
