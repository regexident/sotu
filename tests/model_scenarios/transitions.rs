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

#[test]
fn siblings_below_different_parents_use_the_top_region_as_boundary() {
    let (model, step) = run_one(to_deep(), "Deep", to("Aux"));

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        [
            event("Deep"),
            exit("Deep"),
            exit("Inner"),
            exit("Outer"),
            effect("Taken"),
            entry("Side"),
            entry("Aux"),
        ]
    );
    assert_eq!(model.configuration().cloned(), active(&["Side", "Aux"]));
}

#[test]
fn composite_target_in_another_composite_state_is_entered_by_default() {
    let (model, step) = run_one(to_deep(), "Outer", to_composite("Side"));

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        [
            event("Deep"),
            event("Inner"),
            event("Outer"),
            exit("Deep"),
            exit("Inner"),
            exit("Outer"),
            effect("Taken"),
            entry("Side"),
            entry("Aux"),
        ]
    );
    assert_eq!(model.configuration().cloned(), active(&["Side", "Aux"]));
}

#[test]
fn transition_from_the_top_region_into_a_nested_leaf_enters_each_composite_state() {
    let (model, step) = run_one(at("Idle"), "Idle", to("Deep"));

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        [
            event("Idle"),
            exit("Idle"),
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
fn transition_from_the_top_region_to_a_composite_state_runs_its_initial_transitions() {
    let (model, step) = run_one(at("Idle"), "Idle", to_composite("Outer"));

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        [
            event("Idle"),
            exit("Idle"),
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
fn leaving_a_final_state_runs_no_handler_and_no_exit_behavior_for_it() {
    let (model, step) = run_one(at("Finished"), "Side", to("Idle"));

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        [event("Side"), exit("Side"), effect("Taken"), entry("Idle")]
    );
    assert_eq!(model.configuration().cloned(), active(&["Idle"]));
}

#[test]
fn each_call_handles_one_event_and_leaves_the_machine_in_one_stable_configuration() {
    let mut rig = Rig::new(at("Idle"));
    let first = rig.event(&[("Idle", to("Deep"))]);
    let second = rig.event(&[("Deep", to("Beside"))]);
    let third = rig.event(&[("Beside", to("Aux"))]);
    let fourth = rig.event(&[("Aux", to("Idle"))]);
    let mut model = rig.started();

    let step = model.handle(first);

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        [
            event("Idle"),
            exit("Idle"),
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

    let step = model.handle(second);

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

    let step = model.handle(third);

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        [
            event("Beside"),
            exit("Beside"),
            exit("Inner"),
            exit("Outer"),
            effect("Taken"),
            entry("Side"),
            entry("Aux"),
        ]
    );
    assert_eq!(model.configuration().cloned(), active(&["Side", "Aux"]));

    let step = model.handle(fourth);

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        [
            event("Aux"),
            exit("Aux"),
            exit("Side"),
            effect("Taken"),
            entry("Idle"),
        ]
    );
    assert_eq!(model.configuration().cloned(), active(&["Idle"]));
    assert!(!model.is_poisoned());
}
