//! A choice function that fails.
//!
//! A choice function runs during a transition, so its failure is a failure
//! during the execution of the transition. The trace ends with the choice, and
//! the machine is poisoned unless the machine has a recovery function.

use crate::model::{Branch, Call, Counting, Failed, Failure, Rejection, Response, Target, Vertex};
use crate::rig::{Rig, active, choice, effect, entry, event, exit, to};

/// The call of the choice function that the scenarios of this file let fail.
fn failing_choice() -> Call {
    choice("InInner")
}

/// The hierarchy that starts in `Deep`, with the choice `InInner` in `Inner`,
/// which goes to `Beside`.
fn with_inner_choice() -> Rig {
    Rig::new(Target::vertex("Deep")).with(
        Vertex::choice(
            "InInner",
            [Branch::to(Target::vertex("Beside").with_effect("Chosen"))],
        )
        .inside("Inner"),
    )
}

#[test]
fn failing_choice_function_stops_the_step_and_poisons_the_machine() {
    let mut rig = with_inner_choice();
    let answers = rig.event(&[("Deep", to("InInner"))]);
    let mut model = rig.started_failing_on(failing_choice());

    let step = model.handle(answers);

    assert_eq!(
        step.result,
        Err(Failure::Execution {
            error: failing_choice(),
            recovered: false
        })
    );
    // The trace ends with the choice: neither the exit of `Inner` nor the second
    // effect nor an entry ran.
    assert_eq!(
        step.trace,
        [
            event("Deep"),
            exit("Deep"),
            effect("Taken"),
            failing_choice()
        ]
    );
    assert_eq!(model.configuration(), None);
    assert!(model.is_poisoned());
}

#[test]
fn machine_that_a_failing_choice_function_poisoned_rejects_events_until_reset() {
    let mut rig = with_inner_choice();
    let answers = rig.event(&[("Deep", to("InInner"))]);
    let mut model = rig.started_failing_on(failing_choice());

    let failed = model.handle(answers);
    assert!(matches!(failed.result, Err(Failure::Execution { .. })));

    let rejected = model.handle(answers);

    assert_eq!(
        rejected.result,
        Err(Failure::Rejected {
            event: answers,
            reason: Rejection::Poisoned
        })
    );
    assert_eq!(rejected.trace, []);

    model.disarm();

    let reset = model.reset();

    assert_eq!(reset.result, Ok(()));
    assert_eq!(reset.trace, [entry("Outer"), entry("Inner"), entry("Deep")]);
    assert_eq!(
        model.configuration().cloned(),
        active(&["Outer", "Inner", "Deep"])
    );

    let step = model.handle(answers);

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        model.configuration().cloned(),
        active(&["Outer", "Inner", "Beside"])
    );
}

#[test]
fn failing_choice_function_leads_to_the_recovery_target() {
    let mut rig = with_inner_choice().recovering(Target::vertex("Idle").with_effect("Start"));
    let answers = rig.event(&[("Deep", to("InInner"))]);
    let mut model = rig.started_failing_on(failing_choice());

    let step = model.handle(answers);

    assert_eq!(
        step.result,
        Err(Failure::Execution {
            error: failing_choice(),
            recovered: true
        })
    );
    assert_eq!(
        step.trace,
        [
            event("Deep"),
            exit("Deep"),
            effect("Taken"),
            failing_choice(),
            Call::recovery(),
            effect("Start"),
            entry("Idle"),
        ]
    );
    assert_eq!(model.configuration().cloned(), active(&["Idle"]));
    assert!(!model.is_poisoned());
}

#[test]
fn failing_effect_leaves_the_counter_that_a_choice_reads_unchanged() {
    // `Pick` goes to `Aux` if the counter is at least two, and to `Shallow`
    // otherwise. A failing `Taken` must not count, so the second event sees one.
    let mut rig = Rig::new(Target::vertex("Idle"))
        .counting("Taken", Counting::Add(1))
        .recovering(Target::vertex("Idle"))
        .with(Vertex::choice(
            "Pick",
            [
                Branch::to(Target::vertex("Aux")).with_counter_at_least(2),
                Branch::to(Target::vertex("Shallow")),
            ],
        ));
    let answers = rig.event(&[("Idle", to("Pick"))]);
    let mut model = rig.started();

    model.arm(effect("Taken"));

    let failed = model.handle(answers);

    assert_eq!(
        failed.result,
        Err(Failure::Execution {
            error: effect("Taken"),
            recovered: true
        })
    );
    assert_eq!(
        failed.trace,
        [
            event("Idle"),
            exit("Idle"),
            effect("Taken"),
            Call::recovery(),
            entry("Idle"),
        ]
    );

    model.disarm();

    let step = model.handle(answers);

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        [
            event("Idle"),
            exit("Idle"),
            effect("Taken"),
            choice("Pick"),
            entry("Outer"),
            entry("Shallow"),
        ]
    );
    assert_eq!(
        model.configuration().cloned(),
        active(&["Outer", "Shallow"])
    );
}

#[test]
fn failing_choice_function_of_the_initial_transition_poisons_the_machine() {
    let call = choice("Pick");
    let mut model = Rig::new(Target::vertex("Pick").with_effect("Start"))
        .with(Vertex::choice("Pick", [Branch::to(Target::vertex("Idle"))]))
        .model();

    model.arm(call);

    let step = model.init();

    assert_eq!(
        step.result,
        Err(Failed {
            error: call,
            recovered: false
        })
    );
    assert_eq!(step.trace, [effect("Start"), call]);
    assert_eq!(model.configuration(), None);
    assert!(model.is_poisoned());
}
