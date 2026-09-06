//! The segment that follows a choice when it leaves the composite state of the
//! choice, goes to an exit point or goes to the terminate pseudostate.
//!
//! The segment after a choice has the choice as its source. Its boundary decides
//! which composite states the model exits before the effect of the segment.

use crate::model::{Branch, Failure, Model, Response, Step, Target, Termination, Vertex};
use crate::rig::{Rig, active, choice, effect, entry, event, exit, to};

/// Returns the model, started in `Deep`, and the result of the event in which
/// `Deep` goes to the choice `InInner`, which returns `target`.
fn through_inner_choice(target: Target) -> (Model, Step<Response, Failure>) {
    let mut rig = Rig::new(Target::vertex("Deep"))
        .with(Vertex::choice("InInner", [Branch::to(target)]).inside("Inner"));
    let answers = rig.event(&[("Deep", to("InInner"))]);
    let mut model = rig.started();
    let step = model.handle(answers);

    (model, step)
}

// MARK: Segments that leave the composite state of the choice

#[test]
fn choice_that_returns_its_composite_state_exits_and_enters_it_again() {
    let (model, step) = through_inner_choice(Target::vertex("Inner").with_effect("Chosen"));

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        [
            event("Deep"),
            exit("Deep"),
            effect("Taken"),
            choice("InInner"),
            exit("Inner"),
            effect("Chosen"),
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
fn choice_that_leaves_two_composite_states_exits_them_innermost_first_before_the_effect() {
    let (model, step) = through_inner_choice(Target::vertex("Idle").with_effect("Chosen"));

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        [
            event("Deep"),
            exit("Deep"),
            effect("Taken"),
            choice("InInner"),
            exit("Inner"),
            exit("Outer"),
            effect("Chosen"),
            entry("Idle"),
        ]
    );
    assert_eq!(model.configuration().cloned(), active(&["Idle"]));
}

// MARK: Exit point and terminate

#[test]
fn choice_that_returns_an_exit_point_exits_the_remaining_states_before_the_effect() {
    let (model, step) = through_inner_choice(Target::exit("Leave").with_effect("Chosen"));

    assert_eq!(step.result, Ok(Response::Terminated));
    assert_eq!(
        step.trace,
        [
            event("Deep"),
            exit("Deep"),
            effect("Taken"),
            choice("InInner"),
            exit("Inner"),
            exit("Outer"),
            effect("Chosen"),
        ]
    );
    assert_eq!(model.termination(), Some(Termination::Exited("Leave")));
    assert_eq!(model.configuration(), None);
    assert!(!model.is_poisoned());
}

#[test]
fn choice_that_returns_terminate_runs_the_effect_and_exits_no_further_state() {
    let (model, step) = through_inner_choice(Target::terminate().with_effect("Chosen"));

    assert_eq!(step.result, Ok(Response::Terminated));
    assert_eq!(
        step.trace,
        [
            event("Deep"),
            exit("Deep"),
            effect("Taken"),
            choice("InInner"),
            effect("Chosen"),
        ]
    );
    assert_eq!(model.termination(), Some(Termination::Terminated));
    assert_eq!(model.configuration(), None);
    assert!(!model.is_poisoned());
}
