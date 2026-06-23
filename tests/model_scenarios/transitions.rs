//! The exits, the effect and the entries of an external transition, for each
//! row of the boundary table.

use crate::model::{Answer, Response, Target};
use crate::rig::{Rig, active, effect, entry, event, exit, run_one, to, to_deep, to_plain};

/// The answer of a state that transitions to the composite state `name` with
/// the effect `Taken`.
fn to_composite(name: &'static str) -> Answer {
    to(name)
}

fn at(name: &'static str) -> Target {
    Target::vertex(name)
}

#[test]
fn siblings_exit_the_source_run_the_effect_and_enter_the_target() {
    let (model, step) = run_one(to_deep(), "Deep", to("Beside"));

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        [
            event("Deep"),
            exit("Deep"),
            effect("Taken"),
            entry("Beside")
        ]
    );
    assert_eq!(
        model.configuration().cloned(),
        active(&["Outer", "Inner", "Beside"])
    );
}

#[test]
fn transition_without_an_effect_calls_no_effect_function() {
    let (_, step) = run_one(to_deep(), "Deep", to_plain("Beside"));

    assert_eq!(step.trace, [event("Deep"), exit("Deep"), entry("Beside")]);
}

#[test]
fn external_self_transition_of_a_simple_state_exits_and_enters_it_again() {
    let (model, step) = run_one(to_deep(), "Deep", to("Deep"));

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        [event("Deep"), exit("Deep"), effect("Taken"), entry("Deep")]
    );
    assert_eq!(
        model.configuration().cloned(),
        active(&["Outer", "Inner", "Deep"])
    );
}

#[test]
fn external_self_transition_of_a_composite_state_exits_its_substate_and_enters_by_default() {
    let (model, step) = run_one(at("Beside"), "Inner", to_composite("Inner"));

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        [
            event("Beside"),
            event("Inner"),
            exit("Beside"),
            exit("Inner"),
            effect("Taken"),
            entry("Inner"),
            effect("InnerInitial"),
            entry("Deep"),
        ]
    );
    assert_eq!(
        model.configuration().cloned(),
        active(&["Outer", "Inner", "Deep"])
    );
}

#[test]
fn external_transition_into_a_substate_exits_and_enters_the_source_composite_state() {
    let (model, step) = run_one(at("Beside"), "Outer", to("Deep"));

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        [
            event("Beside"),
            event("Inner"),
            event("Outer"),
            exit("Beside"),
            exit("Inner"),
            exit("Outer"),
            effect("Taken"),
            entry("Outer"),
            entry("Inner"),
            entry("Deep"),
        ]
    );
    assert_eq!(
        model.configuration().cloned(),
        active(&["Outer", "Inner", "Deep"])
    );
}

#[test]
fn transition_to_the_parent_exits_it_and_enters_it_by_default() {
    let (model, step) = run_one(to_deep(), "Deep", to_composite("Inner"));

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        [
            event("Deep"),
            exit("Deep"),
            exit("Inner"),
            effect("Taken"),
            entry("Inner"),
            effect("InnerInitial"),
            entry("Deep"),
        ]
    );
    assert_eq!(
        model.configuration().cloned(),
        active(&["Outer", "Inner", "Deep"])
    );
}

#[test]
fn transition_to_an_outer_ancestor_exits_every_state_below_it_and_enters_it_by_default() {
    let (model, step) = run_one(at("Beside"), "Inner", to_composite("Outer"));

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        [
            event("Beside"),
            event("Inner"),
            exit("Beside"),
            exit("Inner"),
            exit("Outer"),
            effect("Taken"),
            entry("Outer"),
            effect("OuterInitial"),
            entry("Inner"),
            effect("InnerInitial"),
            entry("Deep"),
        ]
    );
    assert_eq!(
        model.configuration().cloned(),
        active(&["Outer", "Inner", "Deep"])
    );
}

#[test]
fn composite_source_exits_its_active_leaf_and_itself_but_not_its_parent() {
    let (model, step) = run_one(to_deep(), "Inner", to("Shallow"));

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        [
            event("Deep"),
            event("Inner"),
            exit("Deep"),
            exit("Inner"),
            effect("Taken"),
            entry("Shallow"),
        ]
    );
    assert_eq!(
        model.configuration().cloned(),
        active(&["Outer", "Shallow"])
    );
}
