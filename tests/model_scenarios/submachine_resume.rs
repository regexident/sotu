//! `Model::start_at` with a configuration that has a child inside a submachine
//! state.

use crate::dock::{Dock, a, child};
use crate::model::{Configuration, Response};
use crate::rig::{effect, entry, event as handler, exit};

/// Returns the configuration with `DockA` active and the child in `Side`.
fn side_of_dock_a() -> Configuration {
    Configuration::of(&["Group", "DockA"]).with_inside(Configuration::of(&["Region", "Side"]))
}

#[test]
fn a_model_resumed_inside_a_child_offers_the_event_to_the_child_first() {
    let mut model = Dock::new().model();

    model.start_at(&side_of_dock_a());

    let step = model.handle(a(child::COMMON));

    assert_eq!(step.result, Ok(Response::Consumed));
    assert_eq!(step.trace, [handler("Side"), handler("Region")]);
    assert_eq!(model.configuration().cloned(), Some(side_of_dock_a()));
}

#[test]
fn a_model_resumed_inside_a_child_exits_the_child_with_the_parent() {
    let mut model = Dock::new().model();

    model.start_at(&side_of_dock_a());

    let step = model.handle(crate::dock::event(crate::dock::LEAVE));

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        [
            handler("DockA"),
            handler("Group"),
            exit("Side"),
            exit("Region"),
            exit("DockA"),
            exit("Group"),
            effect("leave"),
            entry("Idle"),
        ]
    );
}

#[test]
fn start_at_forgets_the_history_of_a_child() {
    // The child of `DockA` recorded `Side` when the parent left it.
    let mut model = Dock::new().started_after(&[
        crate::dock::event(crate::dock::TO_A),
        a(child::STEP),
        crate::dock::event(crate::dock::LEAVE),
    ]);

    model.start_at(&Configuration::of(&["Idle"]));

    let step = model.handle(crate::dock::event(crate::dock::TO_A));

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

#[test]
#[should_panic(expected = "the submachine state `DockA` has no configuration inside")]
fn start_at_a_submachine_state_without_a_configuration_inside_is_refused() {
    let mut model = Dock::new().model();

    model.start_at(&Configuration::of(&["Group", "DockA"]));
}

#[test]
#[should_panic(expected = "the state `Held` is no submachine state")]
fn start_at_a_configuration_inside_a_state_that_is_no_submachine_state_is_refused() {
    let mut model = Dock::new().model();
    let configuration =
        Configuration::of(&["Group", "Held"]).with_inside(Configuration::of(&["Region", "Leaf"]));

    model.start_at(&configuration);
}

#[test]
#[should_panic(expected = "the configuration is no path from the top region to its leaf")]
fn start_at_a_configuration_inside_a_submachine_state_that_skips_a_containing_state_is_refused() {
    let mut model = Dock::new().model();
    let configuration =
        Configuration::of(&["Group", "DockA"]).with_inside(Configuration::of(&["Leaf"]));

    model.start_at(&configuration);
}
