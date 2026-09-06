//! Events that a state defers, the priority of the answers and the recall by the
//! caller.
//!
//! A deferred event goes back to the caller with no behavior run and with the
//! configuration unchanged. The model keeps no pool, so the caller sends the
//! event again after a transition.

use crate::model::{Answer, Response, Target};
use crate::rig::{Rig, active, entry, event, exit, to_plain};

// MARK: Priority of the answers

#[test]
fn deferring_leaf_in_the_top_region_returns_the_event() {
    let mut rig = Rig::new(Target::vertex("Idle"));
    let answers = rig.event(&[("Idle", Answer::Defer)]);
    let mut model = rig.started();

    let step = model.handle(answers);

    assert_eq!(step.result, Ok(Response::Deferred(answers)));
    assert_eq!(step.trace, [event("Idle")]);
    assert_eq!(model.configuration().cloned(), active(&["Idle"]));
}

#[test]
fn deferring_composite_state_returns_the_event_and_hides_the_transition_of_its_container() {
    let mut rig = Rig::new(Target::vertex("Deep"));
    // The leaf has no enabled transition, and `Outer` has a lower priority than
    // `Inner`.
    let answers = rig.event(&[("Inner", Answer::Defer), ("Outer", to_plain("Idle"))]);
    let mut model = rig.started();

    let step = model.handle(answers);

    assert_eq!(step.result, Ok(Response::Deferred(answers)));
    assert_eq!(step.trace, [event("Deep"), event("Inner")]);
    assert_eq!(
        model.configuration().cloned(),
        active(&["Outer", "Inner", "Deep"])
    );
}

#[test]
fn transition_of_the_leaf_wins_over_the_deferral_of_a_containing_state() {
    let mut rig = Rig::new(Target::vertex("Deep"));
    let answers = rig.event(&[("Deep", to_plain("Beside")), ("Inner", Answer::Defer)]);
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
fn handled_by_the_leaf_wins_over_the_deferral_of_a_containing_state() {
    let mut rig = Rig::new(Target::vertex("Deep"));
    let answers = rig.event(&[("Deep", Answer::Handled), ("Inner", Answer::Defer)]);
    let mut model = rig.started();

    let step = model.handle(answers);

    assert_eq!(step.result, Ok(Response::Consumed));
    assert_eq!(step.trace, [event("Deep")]);
    assert_eq!(
        model.configuration().cloned(),
        active(&["Outer", "Inner", "Deep"])
    );
}

// MARK: Recall by the caller

#[test]
fn event_that_two_states_defer_is_consumed_when_the_caller_sends_it_to_a_state_that_handles_it() {
    let mut rig = Rig::new(Target::vertex("Deep"));
    // `Deep` and `Beside` defer the event that `Idle` handles.
    let request = rig.event(&[
        ("Deep", Answer::Defer),
        ("Beside", Answer::Defer),
        ("Idle", Answer::Handled),
    ]);
    let to_beside = rig.event(&[("Deep", to_plain("Beside"))]);
    let to_idle = rig.event(&[("Beside", to_plain("Idle"))]);
    let mut model = rig.started();

    // `Deep` defers the event, and the caller keeps it.
    let step = model.handle(request);

    assert_eq!(step.result, Ok(Response::Deferred(request)));
    assert_eq!(step.trace, [event("Deep")]);
    assert_eq!(
        model.configuration().cloned(),
        active(&["Outer", "Inner", "Deep"])
    );

    // A transition to `Beside` is the signal to send the event again.
    let step = model.handle(to_beside);

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(step.trace, [event("Deep"), exit("Deep"), entry("Beside")]);

    // `Beside` defers the event too, so the caller keeps it again.
    let step = model.handle(request);

    assert_eq!(step.result, Ok(Response::Deferred(request)));
    assert_eq!(step.trace, [event("Beside")]);
    assert_eq!(
        model.configuration().cloned(),
        active(&["Outer", "Inner", "Beside"])
    );

    // A transition to `Idle` is the next signal.
    let step = model.handle(to_idle);

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        [
            event("Beside"),
            exit("Beside"),
            exit("Inner"),
            exit("Outer"),
            entry("Idle"),
        ]
    );

    // `Idle` handles the event that the caller stored.
    let step = model.handle(request);

    assert_eq!(step.result, Ok(Response::Consumed));
    assert_eq!(step.trace, [event("Idle")]);
    assert_eq!(model.configuration().cloned(), active(&["Idle"]));
}
