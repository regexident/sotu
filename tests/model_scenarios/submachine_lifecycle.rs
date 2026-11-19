//! Entry and exit of a submachine state.
//!
//! The expected traces are the ones of the tests of the library that drive a
//! parent with two docks. A name such as `leaf.entry` there is the entry
//! behavior of `Leaf` here.

use crate::dock::{Dock, LEAVE, TO_A, TO_B, TO_GROUP_HISTORY, event};
use crate::model::{Configuration, Response};
use crate::rig::{effect, entry, event as handler, exit};

/// Returns the configuration in which the states `parents` of the parent are
/// active, and the child of the last one is in the states `child`.
fn docked(parents: &[&'static str], child: &[&'static str]) -> Option<Configuration> {
    Some(Configuration::of(parents).with_inside(Configuration::of(child)))
}

// MARK: Entry

#[test]
fn entering_a_submachine_state_runs_its_entry_and_then_the_initial_transition_of_the_child() {
    let mut model = Dock::new().started();

    let step = model.handle(event(TO_A));

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        [
            handler("Idle"),
            exit("Idle"),
            effect("to_a"),
            entry("Group"),
            entry("DockA"),
            effect("child.initial"),
            entry("Region"),
            entry("Leaf"),
        ]
    );
    assert_eq!(
        model.configuration().cloned(),
        docked(&["Group", "DockA"], &["Region", "Leaf"])
    );
}

#[test]
fn a_submachine_state_outside_any_composite_state_enters_only_its_child() {
    let mut model = Dock::new().started();

    let step = model.handle(event(TO_B));

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        [
            handler("Idle"),
            exit("Idle"),
            effect("to_b"),
            entry("DockB"),
            effect("child.initial"),
            entry("Region"),
            entry("Leaf"),
        ]
    );
    assert_eq!(
        model.configuration().cloned(),
        docked(&["DockB"], &["Region", "Leaf"])
    );
}

#[test]
fn a_history_target_that_restores_a_submachine_state_enters_its_child_by_default() {
    let mut model = Dock::new().started_after(&[event(TO_A), event(LEAVE)]);

    let step = model.handle(event(TO_GROUP_HISTORY));

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        [
            handler("Idle"),
            exit("Idle"),
            effect("to_group"),
            entry("Group"),
            entry("DockA"),
            effect("child.initial"),
            entry("Region"),
            entry("Leaf"),
        ]
    );
    assert_eq!(
        model.configuration().cloned(),
        docked(&["Group", "DockA"], &["Region", "Leaf"])
    );
}

#[test]
fn a_history_target_without_a_record_enters_the_default_of_the_composite_state() {
    let mut model = Dock::new().started();

    let step = model.handle(event(TO_GROUP_HISTORY));

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        [
            handler("Idle"),
            exit("Idle"),
            effect("to_group"),
            entry("Group"),
            entry("Held"),
        ]
    );
    assert_eq!(
        model.configuration().cloned(),
        Some(Configuration::of(&["Group", "Held"]))
    );
}

// MARK: Exit

#[test]
fn a_transition_out_of_a_composite_state_exits_the_child_before_the_submachine_state() {
    let mut model = Dock::new().started_after(&[event(TO_A)]);

    // `LEAVE` is no event of the child, so the handler of `DockA` and the
    // handler of `Group` select.
    let step = model.handle(event(LEAVE));

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        [
            handler("DockA"),
            handler("Group"),
            exit("Leaf"),
            exit("Region"),
            exit("DockA"),
            exit("Group"),
            effect("leave"),
            entry("Idle"),
        ]
    );
    assert_eq!(
        model.configuration().cloned(),
        Some(Configuration::of(&["Idle"]))
    );
}

#[test]
fn a_reset_drops_the_child_with_the_parent_and_enters_the_initial_state_again() {
    let mut model = Dock::new().started_after(&[event(TO_A)]);

    let step = model.reset();

    assert_eq!(step.result, Ok(()));
    assert_eq!(step.trace, [entry("Idle")]);
    assert_eq!(
        model.configuration().cloned(),
        Some(Configuration::of(&["Idle"]))
    );
}
