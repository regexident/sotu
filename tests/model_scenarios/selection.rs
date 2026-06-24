//! The selection of the state that answers an event, internal transitions,
//! deferral, and local transitions.

use crate::model::{Answer, Event, Response, Target};
use crate::rig::{Rig, active, effect, entry, event, exit, run_one, to, to_deep, to_plain};

#[test]
fn transition_of_the_leaf_wins_and_no_containing_handler_is_called() {
    let mut rig = Rig::new(to_deep());
    let answers = rig.event(&[
        ("Deep", to_plain("Beside")),
        ("Inner", to_plain("Idle")),
        ("Outer", Answer::Handled),
    ]);
    let mut model = rig.started();

    let step = model.handle(answers);

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(step.trace, [event("Deep"), exit("Deep"), entry("Beside")]);
    assert_eq!(
        model.configuration().cloned(),
        active(&["Outer", "Inner", "Beside"])
    );
}

#[test]
fn state_that_leaves_the_event_unhandled_passes_it_to_each_containing_state() {
    let (model, step) = run_one(to_deep(), "Outer", to_plain("Idle"));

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
            entry("Idle"),
        ]
    );
    assert_eq!(model.configuration().cloned(), active(&["Idle"]));
}

#[test]
fn handled_by_the_leaf_runs_no_exit_or_entry_behavior() {
    let mut rig = Rig::new(to_deep());
    let answers = rig.event(&[("Deep", Answer::Handled), ("Inner", to_plain("Idle"))]);
    let mut model = rig.started();

    let step = model.handle(answers);

    assert_eq!(step.result, Ok(Response::Consumed));
    assert_eq!(step.trace, [event("Deep")]);
    assert_eq!(
        model.configuration().cloned(),
        active(&["Outer", "Inner", "Deep"])
    );
}

#[test]
fn handled_by_a_composite_state_keeps_the_nested_leaf_and_runs_no_exit_or_entry_behavior() {
    let mut rig = Rig::new(to_deep());
    let answers = rig.event(&[("Inner", Answer::Handled), ("Outer", to_plain("Idle"))]);
    let mut model = rig.started();

    let step = model.handle(answers);

    assert_eq!(step.result, Ok(Response::Consumed));
    assert_eq!(step.trace, [event("Deep"), event("Inner")]);
    assert_eq!(
        model.configuration().cloned(),
        active(&["Outer", "Inner", "Deep"])
    );
}

#[test]
fn event_that_no_active_state_answers_is_discarded_and_the_configuration_stays() {
    let mut rig = Rig::new(to_deep());
    let answers = rig.event(&[
        ("Idle", Answer::Handled),
        ("Beside", to_plain("Idle")),
        ("Side", Answer::Handled),
    ]);
    let mut model = rig.started();

    let step = model.handle(answers);

    assert_eq!(step.result, Ok(Response::Discarded));
    assert_eq!(step.trace, [event("Deep"), event("Inner"), event("Outer")]);
    assert_eq!(
        model.configuration().cloned(),
        active(&["Outer", "Inner", "Deep"])
    );
}

#[test]
fn leaf_in_the_top_region_has_no_containing_handler_to_call() {
    let mut rig = Rig::new(Target::vertex("Idle"));
    let answers = rig.event(&[("Outer", Answer::Handled)]);
    let mut model = rig.started();

    let step = model.handle(answers);

    assert_eq!(step.result, Ok(Response::Discarded));
    assert_eq!(step.trace, [event("Idle")]);
    assert_eq!(model.configuration().cloned(), active(&["Idle"]));
}

#[test]
fn deferred_event_returns_to_the_caller_and_runs_no_behavior() {
    let mut rig = Rig::new(to_deep());
    let answers = rig.event(&[("Deep", Answer::Defer), ("Inner", to_plain("Idle"))]);
    let mut model = rig.started();

    let step = model.handle(answers);

    assert_eq!(step.result, Ok(Response::Deferred(answers)));
    assert_eq!(step.trace, [event("Deep")]);
    assert_eq!(
        model.configuration().cloned(),
        active(&["Outer", "Inner", "Deep"])
    );
}

#[test]
fn event_with_an_unknown_kind_is_answered_by_no_rule() {
    let mut rig = Rig::new(to_deep());
    rig.event(&[("Deep", to_plain("Beside"))]);
    let mut model = rig.started();

    let step = model.handle(Event { kind: 99, bits: 0 });

    assert_eq!(step.result, Ok(Response::Discarded));
    assert_eq!(step.trace, [event("Deep"), event("Inner"), event("Outer")]);
}

// MARK: Local transitions

/// The answer of a composite state that takes a local transition to `name`
/// with the effect `Taken`.
fn local_to(name: &'static str) -> Answer {
    Answer::LocalTransition(Target::vertex(name).with_effect("Taken"))
}

#[test]
fn local_transition_to_a_sibling_leaf_exits_and_enters_only_the_leaves() {
    let (model, step) = run_one(to_deep(), "Inner", local_to("Beside"));

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        [
            event("Deep"),
            event("Inner"),
            exit("Deep"),
            effect("Taken"),
            entry("Beside"),
        ]
    );
    assert_eq!(
        model.configuration().cloned(),
        active(&["Outer", "Inner", "Beside"])
    );
}

#[test]
fn external_transition_with_the_same_source_and_target_also_runs_the_behaviors_of_the_composite() {
    let (model, step) = run_one(to_deep(), "Inner", to("Beside"));

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        [
            event("Deep"),
            event("Inner"),
            exit("Deep"),
            exit("Inner"),
            effect("Taken"),
            entry("Inner"),
            entry("Beside"),
        ]
    );
    assert_eq!(
        model.configuration().cloned(),
        active(&["Outer", "Inner", "Beside"])
    );
}

#[test]
fn local_transition_exits_the_composites_below_the_answering_composite() {
    let (model, step) = run_one(to_deep(), "Outer", local_to("Shallow"));

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        [
            event("Deep"),
            event("Inner"),
            event("Outer"),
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
fn local_transition_to_a_nested_leaf_enters_the_composite_between() {
    let (model, step) = run_one(Target::vertex("Shallow"), "Outer", local_to("Deep"));

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        [
            event("Shallow"),
            event("Outer"),
            exit("Shallow"),
            effect("Taken"),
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
fn local_transition_to_a_nested_composite_enters_it_by_default() {
    let (model, step) = run_one(Target::vertex("Shallow"), "Outer", local_to("Inner"));

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        [
            event("Shallow"),
            event("Outer"),
            exit("Shallow"),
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
fn local_transition_without_an_effect_calls_no_effect_function() {
    let plain = Answer::LocalTransition(Target::vertex("Beside"));
    let (_, step) = run_one(to_deep(), "Inner", plain);

    assert_eq!(
        step.trace,
        [event("Deep"), event("Inner"), exit("Deep"), entry("Beside")]
    );
}

#[test]
fn local_transition_to_the_active_leaf_exits_and_enters_it_again() {
    let (model, step) = run_one(Target::vertex("Beside"), "Inner", local_to("Beside"));

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        [
            event("Beside"),
            event("Inner"),
            exit("Beside"),
            effect("Taken"),
            entry("Beside"),
        ]
    );
    assert_eq!(
        model.configuration().cloned(),
        active(&["Outer", "Inner", "Beside"])
    );
}
