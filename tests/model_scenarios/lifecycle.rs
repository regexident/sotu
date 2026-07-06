//! The life of a machine after the initial transition: the rejection of
//! events, `reset` and starting at a configuration.

use crate::model::{
    Answer, Call, Configuration, Event, Failed, Failure, Model, Rejection, Response, Target,
    Termination,
};
use crate::rig::{Rig, active, completion, effect, entry, event, exit, to, to_deep, to_plain};

// MARK: Rejection of events

/// Ends the machine with `answer` of `Deep`, and returns the model, the trace
/// of that event and an event that `Idle` and `Deep` would turn into a
/// transition if the machine were active.
fn ended_by(answer: Answer) -> (Model, Vec<Call>, Event) {
    let mut rig = Rig::new(to_deep());
    let ending = rig.event(&[("Deep", answer)]);
    let moving = rig.event(&[("Idle", to("Beside")), ("Deep", to("Beside"))]);
    let mut model = rig.started();
    let step = model.handle(ending);

    assert_eq!(step.result, Ok(Response::Terminated));

    (model, step.trace, moving)
}

#[test]
fn machine_that_completed_rejects_the_event_and_returns_it() {
    let (mut model, trace, moving) = ended_by(to_plain("Done"));

    let step = model.handle(moving);

    assert_eq!(
        trace,
        [event("Deep"), exit("Deep"), exit("Inner"), exit("Outer")]
    );
    assert_eq!(
        step.result,
        Err(Failure::Rejected {
            event: moving,
            reason: Rejection::Terminated
        })
    );
    assert_eq!(step.trace, []);
    assert_eq!(model.termination(), Some(Termination::Completed));
    assert_eq!(model.configuration(), None);
    assert!(!model.is_poisoned());
}

#[test]
fn machine_that_exited_rejects_the_event_and_returns_it() {
    let (mut model, trace, moving) = ended_by(Answer::Transition(Target::exit("Leave")));

    let step = model.handle(moving);

    assert_eq!(
        trace,
        [event("Deep"), exit("Deep"), exit("Inner"), exit("Outer")]
    );
    assert_eq!(
        step.result,
        Err(Failure::Rejected {
            event: moving,
            reason: Rejection::Terminated
        })
    );
    assert_eq!(step.trace, []);
    assert_eq!(model.termination(), Some(Termination::Exited("Leave")));
}

#[test]
fn machine_that_terminated_rejects_the_event_and_returns_it() {
    let (mut model, trace, moving) = ended_by(Answer::Transition(Target::terminate()));

    let step = model.handle(moving);

    assert_eq!(trace, [event("Deep")]);
    assert_eq!(
        step.result,
        Err(Failure::Rejected {
            event: moving,
            reason: Rejection::Terminated
        })
    );
    assert_eq!(step.trace, []);
    assert_eq!(model.termination(), Some(Termination::Terminated));
}

// MARK: Reset

#[test]
fn reset_of_an_active_machine_runs_the_initial_transition_without_exit_behaviors() {
    let mut rig = Rig::new(Target::vertex("Outer").with_effect("Start"));
    let to_shallow = rig.event(&[("Deep", to_plain("Shallow"))]);
    let to_beside = rig.event(&[("Deep", to_plain("Beside"))]);
    let mut model = rig.started();

    assert_eq!(model.handle(to_shallow).result, Ok(Response::Transitioned));
    assert_eq!(
        model.configuration().cloned(),
        active(&["Outer", "Shallow"])
    );

    let step = model.reset();

    // `Shallow` and `Outer` were active, and neither one is exited.
    assert_eq!(step.result, Ok(()));
    assert_eq!(
        step.trace,
        [
            effect("Start"),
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
    assert_eq!(model.termination(), None);
    assert!(!model.is_poisoned());

    let step = model.handle(to_beside);

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(step.trace, [event("Deep"), exit("Deep"), entry("Beside")]);
}

#[test]
fn reset_of_a_terminated_machine_starts_it_again_and_clears_the_termination() {
    let mut rig = Rig::new(Target::vertex("Deep").with_effect("Start"));
    let ending = rig.event(&[("Deep", Answer::Transition(Target::exit("Leave")))]);
    let mut model = rig.started();

    assert_eq!(model.handle(ending).result, Ok(Response::Terminated));
    assert!(model.termination().is_some());

    let step = model.reset();

    assert_eq!(step.result, Ok(()));
    assert_eq!(
        step.trace,
        [
            effect("Start"),
            entry("Outer"),
            entry("Inner"),
            entry("Deep")
        ]
    );
    assert_eq!(
        model.configuration().cloned(),
        active(&["Outer", "Inner", "Deep"])
    );
    assert_eq!(model.termination(), None);
    assert!(!model.is_poisoned());
}

/// Poisons a model that fails on the exit of `Deep` and returns it, set to
/// fail on nothing, with the event that moves `Deep` to `Beside`.
fn poisoned() -> (Model, Event) {
    let mut rig = Rig::new(Target::vertex("Deep").with_effect("Start"));
    let failing = rig.event(&[("Deep", to_plain("Shallow"))]);
    let moving = rig.event(&[("Deep", to_plain("Beside"))]);
    let mut model = rig.started_failing_on(exit("Deep"));

    let step = model.handle(failing);

    assert_eq!(
        step.result,
        Err(Failure::Execution {
            error: exit("Deep"),
            recovered: false
        })
    );
    assert!(model.is_poisoned());

    model.disarm();

    (model, moving)
}

#[test]
fn reset_of_a_poisoned_machine_starts_it_again() {
    let (mut model, moving) = poisoned();

    let step = model.reset();

    assert_eq!(step.result, Ok(()));
    assert_eq!(
        step.trace,
        [
            effect("Start"),
            entry("Outer"),
            entry("Inner"),
            entry("Deep")
        ]
    );
    assert!(!model.is_poisoned());

    let step = model.handle(moving);

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        model.configuration().cloned(),
        active(&["Outer", "Inner", "Beside"])
    );
}

#[test]
fn failing_entry_in_reset_poisons_the_machine_and_a_later_reset_recovers_it() {
    let (mut model, _) = poisoned();

    model.arm(entry("Deep"));

    let step = model.reset();

    assert_eq!(
        step.result,
        Err(Failed {
            error: entry("Deep"),
            recovered: false
        })
    );
    assert_eq!(
        step.trace,
        [
            effect("Start"),
            entry("Outer"),
            entry("Inner"),
            entry("Deep")
        ]
    );
    assert_eq!(model.configuration(), None);
    assert!(model.is_poisoned());

    model.disarm();

    let step = model.reset();

    assert_eq!(step.result, Ok(()));
    assert_eq!(
        model.configuration().cloned(),
        active(&["Outer", "Inner", "Deep"])
    );
}

#[test]
fn failing_effect_in_reset_of_an_active_machine_runs_no_entry_behavior() {
    let mut model = Rig::new(to_deep()).started();

    model.arm(effect("Start"));

    let step = model.reset();

    assert_eq!(
        step.result,
        Err(Failed {
            error: effect("Start"),
            recovered: false
        })
    );
    assert_eq!(step.trace, [effect("Start")]);
    assert_eq!(model.configuration(), None);
    assert!(model.is_poisoned());
}

#[test]
fn failing_completion_function_in_reset_leaves_the_machine_active_in_the_entered_leaf() {
    let mut model = Rig::new(Target::vertex("Idle"))
        .completing("Idle", Answer::Unhandled)
        .started();

    model.arm(completion("Idle"));

    let step = model.reset();

    assert_eq!(
        step.result,
        Err(Failed {
            error: completion("Idle"),
            recovered: true
        })
    );
    assert_eq!(step.trace, [entry("Idle"), completion("Idle")]);
    assert_eq!(model.configuration().cloned(), active(&["Idle"]));
    assert!(!model.is_poisoned());
}

// MARK: Start at a configuration

#[test]
fn start_at_a_nested_leaf_runs_the_exit_behaviors_of_the_containing_composite_states() {
    let mut rig = Rig::new(to_deep());
    let leaving = rig.event(&[("Deep", to("Idle"))]);
    let mut resumed = rig.model();
    let mut reached = Rig::new(to_deep());
    let same = reached.event(&[("Deep", to("Idle"))]);
    let mut reached = reached.started();

    resumed.start_at(&Configuration::of(&["Outer", "Inner", "Deep"]));

    let expected = [
        event("Deep"),
        exit("Deep"),
        exit("Inner"),
        exit("Outer"),
        effect("Taken"),
        entry("Idle"),
    ];
    let step = resumed.handle(leaving);

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(step.trace, expected);
    assert_eq!(resumed.configuration().cloned(), active(&["Idle"]));

    // A machine that reached `Deep` through its initial transition does the
    // same.
    let step = reached.handle(same);

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(step.trace, expected);
}

#[test]
fn start_at_a_nested_leaf_offers_the_event_to_each_containing_composite_state() {
    let mut rig = Rig::new(to_deep());
    let answers = rig.event(&[("Outer", Answer::Handled)]);
    let mut model = rig.model();

    model.start_at(&Configuration::of(&["Outer", "Inner", "Deep"]));

    let step = model.handle(answers);

    assert_eq!(step.result, Ok(Response::Consumed));
    assert_eq!(step.trace, [event("Deep"), event("Inner"), event("Outer")]);
    assert_eq!(
        model.configuration().cloned(),
        active(&["Outer", "Inner", "Deep"])
    );
}

#[test]
#[should_panic(expected = "the configuration is no path from the top region to its leaf")]
fn start_at_a_configuration_that_skips_a_containing_state_is_refused() {
    let mut model = Rig::new(to_deep()).model();

    model.start_at(&Configuration::of(&["Outer", "Deep"]));
}
