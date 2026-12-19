//! Tests of the entry of a submachine state and of the events that its child
//! selects first.

use sotu::{Failure, Response, Termination};

use super::child::{self, Input as ChildInput, Who};
use super::parent::{Error, Input, Parent, State};
use super::{StateMachine, init, run, send};

/// Returns a machine whose `DockA` is active, with the child in `Leaf`.
fn in_dock_a() -> StateMachine<Parent> {
    let (mut machine, _) = init(Parent::default());

    run(&mut machine, Input::ToA);

    machine
}

// MARK: Entry

// uml[verify sm.core.submachine-state]
// uml[verify sm.sub.submachine-reference]
// uml[verify sm.trans.completion-submachine-state]
#[test]
fn entering_a_submachine_state_runs_its_entry_and_then_the_initial_transition_of_the_child() {
    // The dock refers to a whole machine: its entry surrounds the initial
    // transition of the child, and its configuration holds the leaf of the
    // child. The completion function of `DockA` always returns a transition.
    // It does not run, because the child is not in a final state.
    let (mut machine, _) = init(Parent::default());

    let (result, trace) = send(&mut machine, Input::ToA);

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    assert_eq!(
        trace,
        [
            "idle.event",
            "idle.exit",
            "to_a",
            "group.entry",
            "a.entry",
            "child.initial",
            "region.entry",
            "leaf.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::DockA));
    assert_eq!(machine.dock_a.state(), Some(&child::State::Leaf));
}

// MARK: Priority

#[test]
fn the_leaf_of_the_child_handles_an_event_that_every_state_handles() {
    let mut machine = in_dock_a();

    let (result, trace) = send(&mut machine, Input::A(ChildInput::Common));

    assert!(matches!(result, Ok(Response::Consumed)), "{result:?}");
    assert_eq!(trace, ["leaf.event"]);
}

#[test]
fn the_child_offers_an_event_to_the_leaf_and_then_to_its_composite_state() {
    let mut machine = in_dock_a();

    let (leaf, leaf_trace) = send(&mut machine, Input::A(ChildInput::Winner(Who::Leaf)));
    let (region, region_trace) = send(&mut machine, Input::A(ChildInput::Winner(Who::Region)));

    assert!(matches!(leaf, Ok(Response::Consumed)), "{leaf:?}");
    assert_eq!(leaf_trace, ["leaf.event"]);
    assert!(matches!(region, Ok(Response::Consumed)), "{region:?}");
    assert_eq!(region_trace, ["leaf.event", "region.event"]);
}

#[test]
fn a_composite_state_of_the_child_has_priority_over_the_submachine_state() {
    let mut machine = in_dock_a();

    run(&mut machine, Input::A(ChildInput::Step));
    let (result, trace) = send(&mut machine, Input::A(ChildInput::Common));

    assert!(matches!(result, Ok(Response::Consumed)), "{result:?}");
    assert_eq!(trace, ["side.event", "region.event"]);
}

// sotu[verify submachine.events]
#[test]
fn the_submachine_state_handles_an_event_that_the_child_leaves_unhandled() {
    // The `Probe` map projects the event of the parent and embeds the unhandled
    // event again, so the handler of the dock sees the event of the parent.
    let mut machine = in_dock_a();

    let (result, trace) = send(&mut machine, Input::A(ChildInput::Winner(Who::Dock)));

    assert!(matches!(result, Ok(Response::Consumed)), "{result:?}");
    assert_eq!(trace, ["leaf.event", "region.event", "a.event"]);
}

#[test]
fn a_composite_state_of_the_parent_handles_an_event_that_the_submachine_state_leaves_unhandled() {
    let mut machine = in_dock_a();

    let (result, trace) = send(&mut machine, Input::A(ChildInput::Winner(Who::Group)));

    assert!(matches!(result, Ok(Response::Consumed)), "{result:?}");
    assert_eq!(
        trace,
        ["leaf.event", "region.event", "a.event", "group.event"]
    );
}

#[test]
fn an_event_that_nothing_handles_is_discarded_after_the_child_and_the_parent_saw_it() {
    let mut machine = in_dock_a();

    let (result, trace) = send(&mut machine, Input::Stray);

    assert!(matches!(result, Ok(Response::Discarded)), "{result:?}");
    assert_eq!(trace, ["a.event", "group.event"]);
}

#[test]
fn an_event_that_the_map_does_not_project_goes_straight_to_the_submachine_state() {
    let mut machine = in_dock_a();

    let (result, trace) = send(&mut machine, Input::DockOnly);

    assert!(matches!(result, Ok(Response::Consumed)), "{result:?}");
    assert_eq!(trace, ["a.event"]);
}

#[test]
fn an_event_that_the_map_does_not_project_reaches_the_composite_states_of_the_parent() {
    let mut machine = in_dock_a();

    let (result, trace) = send(&mut machine, Input::GroupOnly);

    assert!(matches!(result, Ok(Response::Consumed)), "{result:?}");
    assert_eq!(trace, ["a.event", "group.event"]);
}

// MARK: Transitions inside the child

// uml[verify sm.trans.completion-submachine-state]
#[test]
fn a_transition_inside_the_child_leaves_the_submachine_state_active() {
    // The completion function of `DockA` does not run, because the child is not
    // in a final state after the transition.
    let mut machine = in_dock_a();

    let (result, trace) = send(&mut machine, Input::A(ChildInput::Step));

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    assert_eq!(
        trace,
        ["leaf.event", "leaf.exit", "child.step", "side.entry"]
    );
    assert_eq!(machine.state(), Some(&State::DockA));
    assert_eq!(machine.dock_a.state(), Some(&child::State::Side));
    assert_eq!(machine.dock_a.entered, 1);
}

// MARK: Deferral

// sotu[verify submachine.events]
#[test]
fn a_deferral_in_the_child_returns_the_event_of_the_parent_with_its_payload() {
    // The `Probe` map embeds the deferred event with its payload.
    let mut machine = in_dock_a();

    let (result, trace) = send(&mut machine, Input::A(ChildInput::Wait(7)));

    let Ok(Response::Deferred(event)) = result else {
        panic!("{result:?}");
    };

    assert_eq!(event, Input::A(ChildInput::Wait(7)));
    assert_eq!(trace, ["leaf.event"]);
    assert_eq!(machine.state(), Some(&State::DockA));
    assert_eq!(machine.dock_a.state(), Some(&child::State::Leaf));
}

// MARK: Termination

#[test]
fn terminate_in_the_child_runs_the_effect_and_no_exit_behavior() {
    let mut machine = in_dock_a();

    let (result, trace) = send(&mut machine, Input::A(ChildInput::Stop));

    assert!(matches!(result, Ok(Response::Terminated)), "{result:?}");
    assert_eq!(trace, ["leaf.event", "child.stop"]);
    assert_eq!(machine.state(), None);
    assert!(!machine.is_poisoned());
    assert!(matches!(
        machine.termination(),
        Some(Termination::Terminated)
    ));
}

// MARK: Exit

// uml[verify sm.core.submachine-state]
#[test]
fn a_transition_out_of_a_parent_composite_exits_the_child_before_the_submachine_state() {
    // The exit of the dock contains the exit of the child.
    let mut machine = in_dock_a();

    let (result, trace) = send(&mut machine, Input::Leave);

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    assert_eq!(
        trace,
        [
            "a.event",
            "group.event",
            "leaf.exit",
            "region.exit",
            "a.exit",
            "group.exit",
            "leave",
            "idle.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Idle));
    assert_eq!(machine.dock_a.entered, 1);
}

// MARK: Selection failure

#[test]
fn a_failing_handler_in_the_child_returns_the_event_of_the_parent_and_changes_nothing() {
    let mut machine = in_dock_a();

    let (result, trace) = send(&mut machine, Input::A(ChildInput::Boom));

    let Err(Failure::Selection { error, event }) = result else {
        panic!("{result:?}");
    };

    assert_eq!(error, Error::Child(child::Error::Handler));
    assert_eq!(event, Input::A(ChildInput::Boom));
    assert_eq!(trace, ["leaf.event"]);
    assert_eq!(machine.state(), Some(&State::DockA));
    assert_eq!(machine.dock_a.state(), Some(&child::State::Leaf));
}
