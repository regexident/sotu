//! Two submachine states of one child description keep their own history, and
//! a restoration or a reset of the parent treats the history of each child.

use crate::dock::{Dock, LEAVE, TO_A, TO_B, TO_GROUP_HISTORY, a, child, event};
use crate::model::Configuration;
use crate::rig::{effect, entry, event as handler, exit};

/// Returns the configuration in which the states `parents` of the parent are
/// active, and the child of the last one is in the states `child`.
fn docked(parents: &[&'static str], child: &[&'static str]) -> Option<Configuration> {
    Some(Configuration::of(parents).with_inside(Configuration::of(child)))
}

#[test]
fn two_submachine_states_of_one_child_type_keep_their_own_history() {
    let mut model = Dock::new().started_after(&[event(TO_A), a(child::STEP)]);

    let to_b = model.handle(event(TO_B));

    // The history of `DockA` holds `Side`, and `DockB` starts by default.
    assert_eq!(
        to_b.trace,
        [
            handler("DockA"),
            exit("Side"),
            exit("Region"),
            exit("DockA"),
            exit("Group"),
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

    let to_a = model.handle(event(TO_A));

    // `DockA` resumes in `Side` and does not enter `Leaf`. The history of
    // `DockB` now holds `Leaf`.
    assert_eq!(
        to_a.trace,
        [
            handler("DockB"),
            exit("Leaf"),
            exit("Region"),
            exit("DockB"),
            effect("to_a"),
            entry("Group"),
            entry("DockA"),
            effect("child.initial"),
            entry("Region"),
            entry("Side"),
        ]
    );
    assert_eq!(
        model.configuration().cloned(),
        docked(&["Group", "DockA"], &["Region", "Side"])
    );

    model.handle(event(TO_B));

    assert_eq!(
        model.configuration().cloned(),
        docked(&["DockB"], &["Region", "Leaf"])
    );
}

#[test]
fn a_history_target_that_restores_a_submachine_state_enters_its_child_with_its_own_history() {
    let mut model = Dock::new().started_after(&[event(TO_A), a(child::STEP), event(LEAVE)]);

    let step = model.handle(event(TO_GROUP_HISTORY));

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
            entry("Side"),
        ]
    );
    assert_eq!(
        model.configuration().cloned(),
        docked(&["Group", "DockA"], &["Region", "Side"])
    );
}

#[test]
fn a_reset_forgets_the_history_of_the_child() {
    let mut model = Dock::new().started_after(&[event(TO_A), a(child::STEP), event(LEAVE)]);

    model.reset();

    let step = model.handle(event(TO_A));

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
}
