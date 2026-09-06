//! Transitions that reach a choice in other ways than an external transition
//! from a leaf: a local or an external transition of the composite state that
//! contains the choice, an initial transition and a completion transition.

use crate::model::{Answer, Branch, Counting, Response, Target, Vertex};
use crate::rig::{Rig, active, choice, completion, effect, entry, event, exit, to_outer};

/// The hierarchy that starts in `Deep`, with the choice `InOuter` in `Outer`,
/// which goes to `Shallow` with the effect `Chosen`.
fn with_outer_choice() -> Rig {
    Rig::new(Target::vertex("Deep")).with(
        Vertex::choice(
            "InOuter",
            [Branch::to(Target::vertex("Shallow").with_effect("Chosen"))],
        )
        .inside("Outer"),
    )
}

#[test]
fn local_transition_to_a_choice_of_its_composite_state_does_not_exit_that_state() {
    let mut rig = with_outer_choice();
    let answers = rig.event(&[(
        "Outer",
        Answer::LocalTransition(Target::vertex("InOuter").with_effect("Taken")),
    )]);
    let mut model = rig.started();

    let step = model.handle(answers);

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
            choice("InOuter"),
            effect("Chosen"),
            entry("Shallow"),
        ]
    );
    assert_eq!(
        model.configuration().cloned(),
        active(&["Outer", "Shallow"])
    );
}

#[test]
fn external_transition_to_a_choice_of_its_composite_state_exits_and_enters_that_state() {
    let mut rig = with_outer_choice();
    let answers = rig.event(&[(
        "Outer",
        Answer::Transition(Target::vertex("InOuter").with_effect("Taken")),
    )]);
    let mut model = rig.started();

    let step = model.handle(answers);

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
            entry("Outer"),
            choice("InOuter"),
            effect("Chosen"),
            entry("Shallow"),
        ]
    );
    assert_eq!(
        model.configuration().cloned(),
        active(&["Outer", "Shallow"])
    );
}

// MARK: Initial and completion transitions

#[test]
fn initial_transition_of_a_composite_state_can_go_to_a_choice_inside_it() {
    // The effect `OuterInitial` counts, so the choice goes to `Beside` after it,
    // and to `Idle` if it did not see the effect.
    let rig = Rig::new(to_outer())
        .counting("OuterInitial", Counting::Add(1))
        .with_initial_of(
            "Outer",
            Target::vertex("InOuter").with_effect("OuterInitial"),
        )
        .with(
            Vertex::choice(
                "InOuter",
                [
                    Branch::to(Target::vertex("Beside").with_effect("Chosen"))
                        .with_counter_at_least(1),
                    Branch::to(Target::vertex("Idle")),
                ],
            )
            .inside("Outer"),
        );

    let (model, trace) = rig.initialized();

    assert_eq!(
        trace,
        [
            effect("Start"),
            entry("Outer"),
            effect("OuterInitial"),
            choice("InOuter"),
            effect("Chosen"),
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
fn completion_transition_can_go_to_a_choice() {
    let rig = Rig::new(Target::vertex("Idle"))
        .completing(
            "Idle",
            Answer::Transition(Target::vertex("Pick").with_effect("Taken")),
        )
        .with(Vertex::choice(
            "Pick",
            [Branch::to(Target::vertex("Shallow").with_effect("Chosen"))],
        ));

    let (model, trace) = rig.initialized();

    assert_eq!(
        trace,
        [
            entry("Idle"),
            completion("Idle"),
            exit("Idle"),
            effect("Taken"),
            choice("Pick"),
            effect("Chosen"),
            entry("Outer"),
            entry("Shallow"),
        ]
    );
    assert_eq!(
        model.configuration().cloned(),
        active(&["Outer", "Shallow"])
    );
}
