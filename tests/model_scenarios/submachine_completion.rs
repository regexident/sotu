//! The completion event of a submachine state, and a child that ends the root
//! machine.
//!
//! The expected traces are the ones of the tests of the library that drive a
//! parent with two docks.

use crate::dock::{A, B, Child, Dock, TO_A, TO_B, a, b, child, event};
use crate::model::{Configuration, Response, Termination};
use crate::rig::{completion, effect, entry, event as handler, exit};

#[test]
fn a_child_that_completes_while_the_parent_enters_it_completes_the_submachine_state() {
    // The completion function of `DockA` runs after the child reached `Done`,
    // and its transition exits the child and the submachine state.
    let dock = Dock::new().with_a(Child::new(A).quick());
    let mut model = dock.started();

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
            completion("Leaf"),
            exit("Leaf"),
            exit("Region"),
            effect("child.finish"),
            completion("DockA"),
            exit("DockA"),
            exit("Group"),
            effect("a.completed"),
            entry("Idle"),
        ]
    );
    assert_eq!(
        model.configuration().cloned(),
        Some(Configuration::of(&["Idle"]))
    );
}

#[test]
fn a_final_child_of_a_submachine_state_without_a_completion_function_stays_active() {
    let dock = Dock::new().with_b(Child::new(B).quick());
    let mut model = dock.started();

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
            completion("Leaf"),
            exit("Leaf"),
            exit("Region"),
            effect("child.finish"),
        ]
    );
    assert_eq!(
        model.configuration().cloned(),
        Some(Configuration::of(&["DockB"]).with_inside(Configuration::of(&["Done"])))
    );
}

#[test]
fn a_child_that_reaches_a_final_state_completes_the_submachine_state_in_the_same_step() {
    let mut model = Dock::new().started_after(&[event(TO_A)]);

    let step = model.handle(a(child::FINISH));

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        [
            handler("Leaf"),
            exit("Leaf"),
            exit("Region"),
            effect("child.finish"),
            completion("DockA"),
            exit("DockA"),
            exit("Group"),
            effect("a.completed"),
            entry("Idle"),
        ]
    );
    assert_eq!(
        model.configuration().cloned(),
        Some(Configuration::of(&["Idle"]))
    );
}

#[test]
fn a_final_child_without_a_completion_function_stays_and_the_submachine_state_handles_events() {
    let mut model = Dock::new().started_after(&[event(TO_B)]);

    let finish = model.handle(b(child::FINISH));

    assert_eq!(finish.result, Ok(Response::Transitioned));
    assert_eq!(
        finish.trace,
        [
            handler("Leaf"),
            exit("Leaf"),
            exit("Region"),
            effect("child.finish"),
        ]
    );
    assert_eq!(
        model.configuration().cloned(),
        Some(Configuration::of(&["DockB"]).with_inside(Configuration::of(&["Done"])))
    );

    // `Leaf` would handle `STEP`, but the child is final and handles nothing.
    let step = model.handle(b(child::STEP));

    assert_eq!(step.result, Ok(Response::Consumed));
    assert_eq!(step.trace, [handler("DockB")]);
    assert_eq!(
        model.configuration().cloned(),
        Some(Configuration::of(&["DockB"]).with_inside(Configuration::of(&["Done"])))
    );
}

#[test]
fn a_child_that_terminates_while_the_parent_enters_it_ends_the_root_machine() {
    let dock = Dock::new().with_a(Child::new(A).stopping_on_completion());
    let mut model = dock.started();

    let step = model.handle(event(TO_A));

    // No exit behavior runs, and nothing is active afterwards.
    assert_eq!(step.result, Ok(Response::Terminated));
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
            completion("Leaf"),
            effect("child.stop"),
        ]
    );
    assert_eq!(model.configuration(), None);
    assert!(!model.is_poisoned());
    assert_eq!(model.termination(), Some(Termination::Terminated));
}
