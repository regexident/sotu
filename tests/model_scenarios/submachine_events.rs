//! The events that a submachine state receives: the child receives an event
//! before the submachine state and the states that contain it.
//!
//! The expected traces are the ones of the tests of the library that drive a
//! parent with two docks.

use crate::dock::{A, DOCK_ONLY, Dock, GROUP_ONLY, STRAY, TO_A, TO_B, a, b, child, event};
use crate::model::{Configuration, Event, Failure, Model, Response, Termination};
use crate::rig::{effect, event as handler};

/// Returns a model whose `DockA` is active, with the child in `Leaf`.
fn in_dock_a() -> Model {
    Dock::new().started_after(&[event(TO_A)])
}

/// Returns the configuration in which the states `parents` of the parent are
/// active, and the child of the last one is in the states `child`.
fn docked(parents: &[&'static str], child: &[&'static str]) -> Option<Configuration> {
    Some(Configuration::of(parents).with_inside(Configuration::of(child)))
}

// MARK: Order of the handlers

#[test]
fn the_leaf_of_the_child_handles_an_event_that_every_state_handles() {
    let mut model = in_dock_a();

    let step = model.handle(a(child::COMMON));

    assert_eq!(step.result, Ok(Response::Consumed));
    assert_eq!(step.trace, [handler("Leaf")]);
}

#[test]
fn the_child_offers_an_event_to_the_leaf_and_then_to_its_composite_state() {
    let mut model = in_dock_a();

    let leaf = model.handle(a(child::WINNER_LEAF));
    let region = model.handle(a(child::WINNER_REGION));

    assert_eq!(leaf.result, Ok(Response::Consumed));
    assert_eq!(leaf.trace, [handler("Leaf")]);
    assert_eq!(region.result, Ok(Response::Consumed));
    assert_eq!(region.trace, [handler("Leaf"), handler("Region")]);
}

#[test]
fn a_composite_state_of_the_child_has_priority_over_the_submachine_state() {
    let mut model = in_dock_a();

    model.handle(a(child::STEP));

    let step = model.handle(a(child::COMMON));

    assert_eq!(step.result, Ok(Response::Consumed));
    assert_eq!(step.trace, [handler("Side"), handler("Region")]);
}

#[test]
fn the_submachine_state_handles_an_event_that_the_child_leaves_unhandled() {
    let mut model = in_dock_a();

    let step = model.handle(a(child::WINNER_DOCK));

    assert_eq!(step.result, Ok(Response::Consumed));
    assert_eq!(
        step.trace,
        [handler("Leaf"), handler("Region"), handler("DockA")]
    );
}

#[test]
fn a_composite_state_of_the_parent_handles_an_event_that_the_submachine_state_leaves_unhandled() {
    let mut model = in_dock_a();

    let step = model.handle(a(child::WINNER_GROUP));

    assert_eq!(step.result, Ok(Response::Consumed));
    assert_eq!(
        step.trace,
        [
            handler("Leaf"),
            handler("Region"),
            handler("DockA"),
            handler("Group"),
        ]
    );
}

#[test]
fn an_event_that_the_map_does_not_project_goes_straight_to_the_submachine_state() {
    let mut model = in_dock_a();

    let step = model.handle(event(DOCK_ONLY));

    assert_eq!(step.result, Ok(Response::Consumed));
    assert_eq!(step.trace, [handler("DockA")]);
}

#[test]
fn an_event_that_the_map_does_not_project_reaches_the_composite_states_of_the_parent() {
    let mut model = in_dock_a();

    let step = model.handle(event(GROUP_ONLY));

    assert_eq!(step.result, Ok(Response::Consumed));
    assert_eq!(step.trace, [handler("DockA"), handler("Group")]);
}

#[test]
fn an_event_that_nothing_handles_is_discarded_after_the_submachine_state_saw_it() {
    let mut model = in_dock_a();

    let step = model.handle(event(STRAY));

    assert_eq!(step.result, Ok(Response::Discarded));
    assert_eq!(step.trace, [handler("DockA"), handler("Group")]);
}

#[test]
fn an_event_that_the_child_and_the_parent_leave_unhandled_is_discarded_after_both_saw_it() {
    // Only `Leaf` answers `WAIT`, and `Side` does not. No state of the parent
    // answers it.
    let mut model = in_dock_a();

    model.handle(a(child::STEP));

    let step = model.handle(a(child::WAIT));

    assert_eq!(step.result, Ok(Response::Discarded));
    assert_eq!(
        step.trace,
        [
            handler("Side"),
            handler("Region"),
            handler("DockA"),
            handler("Group"),
        ]
    );
}

#[test]
fn a_parent_names_the_event_map_of_each_submachine_state() {
    let mut model = Dock::new().started_after(&[event(TO_B)]);

    let b_step = model.handle(b(child::WINNER_DOCK));
    let a_step = model.handle(a(child::WINNER_LEAF));

    assert_eq!(b_step.result, Ok(Response::Consumed));
    assert_eq!(
        b_step.trace,
        [handler("Leaf"), handler("Region"), handler("DockB")]
    );
    // `DockA` is not active, and its map projects the kinds that start at `A`.
    // `DockB` does not project them.
    assert_eq!(a_step.result, Ok(Response::Discarded));
    assert_eq!(a_step.trace, [handler("DockB")]);
}

// MARK: Deferral and termination

#[test]
fn a_deferral_in_the_child_returns_the_event_with_its_payload() {
    let mut model = in_dock_a();
    let waiting = Event {
        kind: A + child::WAIT,
        bits: 7,
    };

    let step = model.handle(waiting);

    assert_eq!(step.result, Ok(Response::Deferred(waiting)));
    assert_eq!(step.trace, [handler("Leaf")]);
    assert_eq!(
        model.configuration().cloned(),
        docked(&["Group", "DockA"], &["Region", "Leaf"])
    );
}

#[test]
fn terminate_in_the_child_runs_the_effect_and_no_exit_behavior() {
    let mut model = in_dock_a();

    let step = model.handle(a(child::STOP));

    assert_eq!(step.result, Ok(Response::Terminated));
    assert_eq!(step.trace, [handler("Leaf"), effect("child.stop")]);
    assert_eq!(model.configuration(), None);
    assert!(!model.is_poisoned());
    assert_eq!(model.termination(), Some(Termination::Terminated));
}

// MARK: Selection failure

#[test]
fn a_failing_handler_in_the_child_returns_the_event_and_changes_nothing() {
    let mut model = in_dock_a();

    model.arm(handler("Leaf"));

    let event = a(child::COMMON);
    let step = model.handle(event);

    assert_eq!(
        step.result,
        Err(Failure::Selection {
            error: handler("Leaf"),
            event
        })
    );
    assert_eq!(step.trace, [handler("Leaf")]);
    assert_eq!(
        model.configuration().cloned(),
        docked(&["Group", "DockA"], &["Region", "Leaf"])
    );
}
