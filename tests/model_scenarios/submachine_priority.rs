//! Transitions inside the child of a submachine state, and the priority of
//! conflicting transitions across the boundary of the submachine state.
//!
//! The event `CONFLICT` makes a transition in the leaf of the child, in the
//! composite state of the child, in the submachine state and in the composite
//! state of the parent. The transition of the nearest state fires, and the
//! transitions of the other states do not run.

use crate::dock::{Dock, TO_A, a, child, event};
use crate::model::{Configuration, Model, Response};
use crate::rig::{effect, entry, event as handler, exit};

/// Returns a model whose `DockA` is active, with the child in `Leaf`.
fn in_dock_a() -> Model {
    Dock::new().started_after(&[event(TO_A)])
}

/// Returns the configuration in which the states `parents` of the parent are
/// active, and the child of the last one is in the states `child`.
fn docked(parents: &[&'static str], child: &[&'static str]) -> Option<Configuration> {
    Some(Configuration::of(parents).with_inside(Configuration::of(child)))
}

#[test]
fn a_transition_inside_the_child_leaves_the_submachine_state_active() {
    // The completion function of `DockA` does not run, because the child is not
    // in a final state after the transition.
    let mut model = in_dock_a();

    let step = model.handle(a(child::STEP));

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        [
            handler("Leaf"),
            exit("Leaf"),
            effect("child.step"),
            entry("Side"),
        ]
    );
    assert_eq!(
        model.configuration().cloned(),
        docked(&["Group", "DockA"], &["Region", "Side"])
    );
}

#[test]
fn the_transition_of_the_leaf_of_the_child_fires_before_each_containing_state() {
    let mut model = in_dock_a();

    let step = model.handle(a(child::CONFLICT));

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        [
            handler("Leaf"),
            exit("Leaf"),
            effect("child.conflict"),
            entry("Side"),
        ]
    );
    assert_eq!(
        model.configuration().cloned(),
        docked(&["Group", "DockA"], &["Region", "Side"])
    );
}

#[test]
fn the_transition_of_a_composite_state_of_the_child_fires_before_the_submachine_state() {
    let mut model = in_dock_a();

    model.handle(a(child::STEP));

    let step = model.handle(a(child::CONFLICT));

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        [
            handler("Side"),
            handler("Region"),
            exit("Side"),
            exit("Region"),
            effect("region.conflict"),
            entry("Idle"),
        ]
    );
    assert_eq!(
        model.configuration().cloned(),
        docked(&["Group", "DockA"], &["Idle"])
    );
}

#[test]
fn the_transition_of_the_submachine_state_fires_before_a_composite_state_of_the_parent() {
    let mut model = in_dock_a();

    // The child is in its own `Idle` afterwards, which no composite state of the
    // child contains.
    model.handle(a(child::STEP));
    model.handle(a(child::CONFLICT));

    let step = model.handle(a(child::CONFLICT));

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        [
            handler("Idle"),
            handler("DockA"),
            exit("Idle"),
            exit("DockA"),
            exit("Group"),
            effect("a.conflict"),
            entry("Idle"),
        ]
    );
    assert_eq!(
        model.configuration().cloned(),
        Some(Configuration::of(&["Idle"]))
    );
}
