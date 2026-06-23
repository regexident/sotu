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
