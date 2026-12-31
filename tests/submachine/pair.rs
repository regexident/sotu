//! Scenarios of a parent and a child that are written by hand. The two machines
//! use only the public items of the library, so the scenarios show that these
//! items are enough.
//!
//! Each test asserts the complete trace of behavior calls, the response and the
//! configuration.

mod child;
mod discard;
mod parent;

use sotu::blocking::{Behavior, StateMachine, Uninitialized};
use sotu::submachine::{Entered, Entrance};
use sotu::{Response, Submachine};

use crate::Trace;
use crate::steps_blocking::{init, run, send};
use child::{Child, Event, Marker, State as ChildState};
use parent::{Parent, State};

/// Returns a machine whose `DockA` is active, with the child in `Leaf`.
fn machine_in_dock_a() -> StateMachine<Parent<Child>> {
    let (mut machine, _) = init(Parent::<Child>::default());

    run(&mut machine, Event::ToA);

    machine
}

// uml[verify sm.core.submachine-state]
// uml[verify sm.sub.submachine-reference]
// uml[verify sm.trans.completion-submachine-state]
#[test]
fn entering_a_submachine_state_runs_its_entry_and_then_the_initial_transition_of_the_child() {
    // The dock refers to a whole machine: its entry comes before the initial
    // transition of the child, and its field holds the leaf of the child. The
    // child is not in a final state, so the dock does not complete.
    let (mut machine, _) = init(Parent::<Child>::default());

    let (result, trace) = send(&mut machine, Event::ToA);

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    assert_eq!(
        trace,
        [
            "idle.event",
            "idle.exit",
            "to_a",
            "frame.entry",
            "a.entry",
            "child.initial",
            "region.entry",
            "region.initial",
            "leaf.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::DockA(None)));
    assert_eq!(machine.dock_a.state(), Some(&ChildState::Leaf(None)));
}

// sotu[verify submachine.events]
#[test]
fn the_submachine_state_handles_an_event_that_the_child_leaves_unhandled() {
    // `Probe` gives the event to the child and the unhandled event back to the
    // parent, so each state of the child selects before the dock does.
    let mut machine = machine_in_dock_a();

    let (result, trace) = send(&mut machine, Event::Ping);

    assert!(matches!(result, Ok(Response::Consumed)), "{result:?}");
    assert_eq!(trace, ["leaf.event", "region.event", "a.event"]);
    assert_eq!(machine.state(), Some(&State::DockA(None)));
    assert_eq!(machine.dock_a.state(), Some(&ChildState::Leaf(None)));
}

// sotu[verify submachine.events]
#[test]
fn a_parent_names_the_event_map_of_each_submachine_state() {
    // `MapB` turns `Poke` into `Ping` for the child and back into `Poke` for the
    // dock. It gives `Ping` to the dock and not to the child.
    let (mut machine, _) = init(Parent::<Child>::default());

    run(&mut machine, Event::ToB);
    let (poke, poke_trace) = send(&mut machine, Event::Poke);
    let (ping, ping_trace) = send(&mut machine, Event::Ping);

    assert!(matches!(poke, Ok(Response::Consumed)), "{poke:?}");
    assert_eq!(poke_trace, ["leaf.event", "region.event", "b.poke"]);
    assert!(matches!(ping, Ok(Response::Consumed)), "{ping:?}");
    assert_eq!(ping_trace, ["b.ping"]);
    assert_eq!(machine.state(), Some(&State::DockB));
    assert_eq!(machine.dock_b.state(), Some(&ChildState::Leaf(None)));
}

// uml[verify sm.trans.completion-submachine-state]
// uml[verify sm.sub.submachine-exit]
#[test]
fn a_child_that_reaches_a_final_state_completes_the_submachine_state_in_the_same_step() {
    let mut machine = machine_in_dock_a();

    let (result, trace) = send(&mut machine, Event::Finish);

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    assert_eq!(
        trace,
        [
            "leaf.event",
            "leaf.exit",
            "region.exit",
            "child.finish",
            "a.completion",
            "a.exit",
            "frame.exit",
            "a.completed",
            "idle.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Idle));
    assert_eq!(machine.dock_a.state(), None);
}

// uml[verify sm.entry.entry-point-effect-after-entry]
// uml[verify sm.entry.entry-point-behavior-sequence]
// uml[verify sm.sub.entry-point-regions]
// uml[verify sm.sub.entry-reference-target]
// uml[verify sm.sub.entry-point-kind]
// uml[verify sm.sub.connection-point-reference]
#[test]
fn an_entry_point_to_a_state_in_a_composite_state_skips_every_initial_transition() {
    let (mut machine, _) = init(Parent::<Child>::default());

    let (result, trace) = send(&mut machine, Event::ViaA);

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    // The effect of the entry point runs after the entry of the dock. The
    // initial effect of the child and the one of `Region` do not run.
    assert_eq!(
        trace,
        [
            "idle.event",
            "idle.exit",
            "via_a",
            "frame.entry",
            "a.entry",
            "child.point",
            "region.entry",
            "leaf.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::DockA(None)));
    assert_eq!(machine.dock_a.state(), Some(&ChildState::Leaf(None)));
}

// uml[verify sm.sub.exit-point-kind]
// uml[verify sm.sub.exit-point-inverse]
// uml[verify sm.sub.exit-reference-source]
// uml[verify sm.entry.exit-point-exit-behavior]
// uml[verify sm.entry.exit-point-behavior-sequence]
// uml[verify sm.sub.submachine-exit]
// sotu[verify submachine.continuation]
#[test]
fn a_transition_to_an_exit_point_exits_the_child_before_the_submachine_state() {
    let mut machine = machine_in_dock_a();

    let (result, trace) = send(&mut machine, Event::Leave);

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    // The child exits innermost first and runs its effect. Then the dock and
    // `Frame` exit, the effect of the continuation runs, and the target enters.
    assert_eq!(
        trace,
        [
            "leaf.event",
            "leaf.exit",
            "region.exit",
            "child.out",
            "a.exit",
            "frame.exit",
            "a.out",
            "idle.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Idle));
    assert_eq!(machine.dock_a.state(), None);
}

// sotu[verify submachine.encapsulation]
#[test]
fn a_resumed_parent_whose_field_has_no_configuration_gives_the_event_to_its_own_handler() {
    let mut machine = Uninitialized::new(Parent::<Child>::default()).resume(State::DockA(None));

    assert_eq!(machine.dock_a.state(), None);

    let (result, trace) = send(&mut machine, Event::Finish);

    assert!(matches!(result, Ok(Response::Discarded)), "{result:?}");
    assert_eq!(trace, ["a.event", "frame.event"]);
    assert_eq!(machine.state(), Some(&State::DockA(None)));
}

// sotu[verify submachine.record+1]
// sotu[verify state.data+1]
#[test]
fn a_second_exit_of_a_child_keeps_its_record() {
    let mut parent = Parent::<Child>::default();
    let dock = State::DockA(None);
    let mut trace = Trace::new();

    parent.dock_a = Submachine::resume(
        Child::default(),
        ChildState::Leaf(Some(Marker("leaf.dropped"))),
    );

    assert_eq!(parent.submachine_exit(&dock, &mut trace), Ok(()));
    assert_eq!(trace, ["leaf.exit", "region.exit", "a.exit"]);
    assert_eq!(parent.dock_a.state(), None);
    trace.clear();

    // The field holds a record, which is not an active leaf. Only the exit
    // behavior of the dock runs, and the data of the record does not drop.
    assert_eq!(parent.submachine_exit(&dock, &mut trace), Ok(()));
    assert_eq!(trace, ["a.exit"]);
    trace.clear();

    let entered = parent.submachine_enter(Entrance::Restored(State::DockA(None)), &mut trace);

    assert!(matches!(entered, Ok(Entered::State(State::DockA(None)))));
    assert_eq!(trace, ["a.entry", "region.entry", "leaf.entry"]);
    assert!(matches!(
        parent.dock_a.state(),
        Some(ChildState::Leaf(Some(_)))
    ));

    assert_eq!(parent.submachine_exit(&dock, &mut trace), Ok(()));
    trace.clear();

    // A default entry drops the record, with its data, before the initial
    // transition of the child.
    let entered = parent.submachine_enter(Entrance::State(State::DockA(None)), &mut trace);

    assert!(matches!(entered, Ok(Entered::State(State::DockA(None)))));
    assert_eq!(
        trace,
        [
            "a.entry",
            "leaf.dropped",
            "child.initial",
            "region.entry",
            "region.initial",
            "leaf.entry",
        ]
    );
}

// sotu[verify submachine.record+1]
#[test]
fn a_child_that_leaves_through_an_exit_point_keeps_the_data_of_its_leaf_as_its_record() {
    let child = Submachine::resume(
        Child::default(),
        ChildState::Leaf(Some(Marker("leaf.dropped"))),
    );
    let parent = Parent {
        dock_a: child,
        ..Parent::default()
    };
    let mut machine = Uninitialized::new(parent).resume(State::DockA(None));

    run(&mut machine, Event::Leave);

    assert_eq!(machine.state(), Some(&State::Idle));
    assert_eq!(machine.dock_a.state(), None);

    let mut trace = Trace::new();
    let entered = machine.submachine_enter(Entrance::Restored(State::DockA(None)), &mut trace);

    // The data of the record did not drop, and no initial transition runs.
    assert!(matches!(entered, Ok(Entered::State(State::DockA(None)))));
    assert_eq!(trace, ["a.entry", "region.entry", "leaf.entry"]);
    assert!(matches!(
        machine.dock_a.state(),
        Some(ChildState::Leaf(Some(_)))
    ));
}

#[test]
fn a_restored_entry_of_a_child_without_a_record_runs_its_initial_transition() {
    let mut parent = Parent::<Child>::default();
    let mut trace = Trace::new();

    let entered = parent.submachine_enter(Entrance::Restored(State::DockA(None)), &mut trace);

    assert!(matches!(entered, Ok(Entered::State(State::DockA(None)))));
    assert_eq!(
        trace,
        [
            "a.entry",
            "child.initial",
            "region.entry",
            "region.initial",
            "leaf.entry"
        ]
    );
    assert_eq!(parent.dock_a.state(), Some(&ChildState::Leaf(None)));
}

// sotu[verify submachine.record]
#[test]
fn a_restored_entry_restores_each_level_of_submachines_at_its_record() {
    let mut parent = Parent::<Parent<Child>>::default();
    let dock = State::DockA(None);
    let child = Submachine::resume(Child::default(), ChildState::Leaf(Some(Marker("leaf"))));
    let mut trace = Trace::new();

    parent.dock_a = Submachine::resume(
        Parent {
            dock_a: child,
            ..Parent::default()
        },
        State::DockA(None),
    );

    assert_eq!(parent.submachine_exit(&dock, &mut trace), Ok(()));
    trace.clear();

    let entered = parent.submachine_enter(Entrance::Restored(State::DockA(None)), &mut trace);

    // No initial transition of a level runs.
    assert!(matches!(entered, Ok(Entered::State(State::DockA(None)))));
    assert_eq!(
        trace,
        [
            "a.entry",
            "frame.entry",
            "a.entry",
            "region.entry",
            "leaf.entry"
        ]
    );
    assert!(matches!(
        parent.dock_a.dock_a.state(),
        Some(ChildState::Leaf(Some(_)))
    ));
}

#[test]
fn entering_the_outer_submachine_state_enters_each_level_in_order() {
    let (mut machine, _) = init(Parent::<Parent<Child>>::default());

    let (result, trace) = send(&mut machine, Event::ViaA);

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    // The outer dock enters the inner parent through its entry point, and this
    // entry point goes to the dock of the inner parent.
    assert_eq!(
        trace,
        [
            "idle.event",
            "idle.exit",
            "via_a",
            "frame.entry",
            "a.entry",
            "parent.point",
            "frame.entry",
            "a.entry",
            "child.point",
            "region.entry",
            "leaf.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::DockA(None)));
    assert_eq!(machine.dock_a.state(), Some(&State::DockA(None)));
    assert_eq!(machine.dock_a.dock_a.state(), Some(&ChildState::Leaf(None)));
}
