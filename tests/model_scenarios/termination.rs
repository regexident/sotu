//! The three ways in which a root machine ends: a final state in the top
//! region, an exit point and the terminate pseudostate.

use crate::model::{Answer, Failure, Response, Target, Termination};
use crate::rig::{Rig, completion, effect, entry, event, exit, run_one, to, to_deep, to_plain};

fn leave() -> Target {
    Target::exit("Leave").with_effect("Taken")
}

// MARK: Final state in the top region

#[test]
fn transition_from_a_nested_leaf_to_a_top_level_final_state_completes_the_machine() {
    let (model, step) = run_one(to_deep(), "Deep", to("Done"));

    assert_eq!(step.result, Ok(Response::Terminated));
    assert_eq!(
        step.trace,
        [
            event("Deep"),
            exit("Deep"),
            exit("Inner"),
            exit("Outer"),
            effect("Taken"),
        ]
    );
    assert_eq!(model.termination(), Some(Termination::Completed));
    assert_eq!(model.configuration(), None);
    assert!(!model.is_poisoned());
}

#[test]
fn completion_transition_to_a_top_level_final_state_completes_the_machine_in_init() {
    let rig = Rig::new(Target::vertex("Idle")).completing("Idle", to_plain("Done"));

    let (model, trace) = rig.initialized();

    assert_eq!(trace, [entry("Idle"), completion("Idle"), exit("Idle")]);
    assert_eq!(model.termination(), Some(Termination::Completed));
    assert_eq!(model.configuration(), None);
    assert!(!model.is_poisoned());
}

#[test]
fn initial_transition_to_a_top_level_final_state_completes_the_machine_without_entry_behavior() {
    let (model, trace) = Rig::new(Target::vertex("Done").with_effect("Start")).initialized();

    assert_eq!(trace, [effect("Start")]);
    assert_eq!(model.termination(), Some(Termination::Completed));
    assert_eq!(model.configuration(), None);
}

// MARK: Terminate

#[test]
fn transition_to_terminate_runs_the_effect_and_no_exit_behavior() {
    let answer = Answer::Transition(Target::terminate().with_effect("Taken"));
    let (model, step) = run_one(to_deep(), "Deep", answer);

    assert_eq!(step.result, Ok(Response::Terminated));
    assert_eq!(step.trace, [event("Deep"), effect("Taken")]);
    assert_eq!(model.termination(), Some(Termination::Terminated));
    assert_eq!(model.configuration(), None);
    assert!(!model.is_poisoned());
}

#[test]
fn initial_transition_to_terminate_runs_its_effect_and_ends_the_machine() {
    let (model, trace) = Rig::new(Target::terminate().with_effect("Start")).initialized();

    assert_eq!(trace, [effect("Start")]);
    assert_eq!(model.termination(), Some(Termination::Terminated));
    assert_eq!(model.configuration(), None);
    assert!(!model.is_poisoned());
}

#[test]
fn completion_transition_to_terminate_runs_no_exit_behavior_in_init() {
    let answer = Answer::Transition(Target::terminate().with_effect("Taken"));
    let rig = Rig::new(Target::vertex("Idle")).completing("Idle", answer);

    let (model, trace) = rig.initialized();

    assert_eq!(trace, [entry("Idle"), completion("Idle"), effect("Taken")]);
    assert_eq!(model.termination(), Some(Termination::Terminated));
    assert_eq!(model.configuration(), None);
}

#[test]
fn failing_effect_of_a_transition_to_terminate_poisons_the_machine_without_termination() {
    let answer = Answer::Transition(Target::terminate().with_effect("Taken"));
    let mut rig = Rig::new(to_deep());
    let event_to_terminate = rig.event(&[("Deep", answer)]);
    let mut model = rig.started_failing_on(effect("Taken"));

    let step = model.handle(event_to_terminate);

    assert_eq!(
        step.result,
        Err(Failure::Execution {
            error: effect("Taken"),
            recovered: false
        })
    );
    assert_eq!(step.trace, [event("Deep"), effect("Taken")]);
    assert_eq!(model.termination(), None);
    assert!(model.is_poisoned());
}

// MARK: Exit point

#[test]
fn transition_to_an_exit_point_exits_every_state_before_the_effect_and_ends_the_machine() {
    let (model, step) = run_one(to_deep(), "Deep", Answer::Transition(leave()));

    assert_eq!(step.result, Ok(Response::Terminated));
    assert_eq!(
        step.trace,
        [
            event("Deep"),
            exit("Deep"),
            exit("Inner"),
            exit("Outer"),
            effect("Taken"),
        ]
    );
    assert_eq!(model.termination(), Some(Termination::Exited("Leave")));
    assert_eq!(model.configuration(), None);
    assert!(!model.is_poisoned());
}

#[test]
fn initial_transition_to_an_exit_point_runs_its_effect_and_ends_the_machine() {
    let (model, trace) = Rig::new(Target::exit("Leave").with_effect("Start")).initialized();

    assert_eq!(trace, [effect("Start")]);
    assert_eq!(model.termination(), Some(Termination::Exited("Leave")));
    assert_eq!(model.configuration(), None);
    assert!(!model.is_poisoned());
}

#[test]
fn completion_transition_to_an_exit_point_ends_the_machine_in_init() {
    let rig = Rig::new(Target::vertex("Idle")).completing("Idle", Answer::Transition(leave()));

    let (model, trace) = rig.initialized();

    assert_eq!(
        trace,
        [
            entry("Idle"),
            completion("Idle"),
            exit("Idle"),
            effect("Taken")
        ]
    );
    assert_eq!(model.termination(), Some(Termination::Exited("Leave")));
    assert_eq!(model.configuration(), None);
}

#[test]
fn failing_exit_behavior_on_the_way_to_an_exit_point_poisons_the_machine_without_termination() {
    let mut rig = Rig::new(to_deep());
    let answers = rig.event(&[("Deep", Answer::Transition(leave()))]);
    let mut model = rig.started_failing_on(exit("Inner"));

    let step = model.handle(answers);

    assert_eq!(
        step.result,
        Err(Failure::Execution {
            error: exit("Inner"),
            recovered: false
        })
    );
    assert_eq!(step.trace, [event("Deep"), exit("Deep"), exit("Inner")]);
    assert_eq!(model.termination(), None);
    assert!(model.is_poisoned());
}

#[test]
fn failing_effect_of_a_transition_to_an_exit_point_poisons_the_machine_without_termination() {
    let mut rig = Rig::new(to_deep());
    let answers = rig.event(&[("Deep", Answer::Transition(leave()))]);
    let mut model = rig.started_failing_on(effect("Taken"));

    let step = model.handle(answers);

    assert_eq!(
        step.result,
        Err(Failure::Execution {
            error: effect("Taken"),
            recovered: false
        })
    );
    assert_eq!(
        step.trace,
        [
            event("Deep"),
            exit("Deep"),
            exit("Inner"),
            exit("Outer"),
            effect("Taken"),
        ]
    );
    assert_eq!(model.termination(), None);
    assert!(model.is_poisoned());
}

#[test]
fn exit_point_in_an_initial_transition_exits_the_composite_state_that_was_entered_first() {
    let rig = Rig::new(Target::vertex("Outer"))
        .with_initial_of("Outer", Target::exit("Leave").with_effect("OuterInitial"));

    let (model, trace) = rig.initialized();

    assert_eq!(
        trace,
        [entry("Outer"), exit("Outer"), effect("OuterInitial")]
    );
    assert_eq!(model.termination(), Some(Termination::Exited("Leave")));
    assert_eq!(model.configuration(), None);
}
