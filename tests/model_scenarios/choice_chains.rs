//! Chains of choices and the entry of composite states below a choice.
//!
//! A choice function returns the next segment of the transition, and that
//! segment can go to another choice. Each choice function runs after the effect
//! of the segment that led to it.

use crate::model::{Branch, Counting, Response, Target, Vertex};
use crate::rig::{Rig, active, choice, effect, entry, event, exit, to, to_plain};

#[test]
fn chained_choices_run_in_order_each_after_the_preceding_effect() {
    // `Then` goes to `Shallow` if it sees the effect `Chosen` of the segment
    // that led to it, and to `Aux` otherwise.
    let mut rig = Rig::new(Target::vertex("Idle"))
        .counting("Chosen", Counting::Add(1))
        .with(Vertex::choice(
            "Pick",
            [Branch::to(Target::vertex("Then").with_effect("Chosen"))],
        ))
        .with(Vertex::choice(
            "Then",
            [
                Branch::to(Target::vertex("Shallow").with_effect("Chained"))
                    .with_counter_at_least(1),
                Branch::to(Target::vertex("Aux").with_effect("Chained")),
            ],
        ));
    let answers = rig.event(&[("Idle", to("Pick"))]);
    let mut model = rig.started();

    let step = model.handle(answers);

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        [
            event("Idle"),
            exit("Idle"),
            effect("Taken"),
            choice("Pick"),
            effect("Chosen"),
            choice("Then"),
            effect("Chained"),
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
fn chained_choice_in_a_containing_composite_state_exits_only_the_inner_one() {
    let mut rig = Rig::new(Target::vertex("Deep"))
        .with(
            Vertex::choice(
                "InInner",
                [Branch::to(Target::vertex("InOuter").with_effect("Chosen"))],
            )
            .inside("Inner"),
        )
        .with(
            Vertex::choice(
                "InOuter",
                [Branch::to(Target::vertex("Shallow").with_effect("Chained"))],
            )
            .inside("Outer"),
        );
    let answers = rig.event(&[("Deep", to("InInner"))]);
    let mut model = rig.started();

    let step = model.handle(answers);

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
            choice("InOuter"),
            effect("Chained"),
            entry("Shallow"),
        ]
    );
    assert_eq!(
        model.configuration().cloned(),
        active(&["Outer", "Shallow"])
    );
}

#[test]
fn choice_that_returns_a_nested_composite_state_enters_its_parent_first() {
    let mut rig = Rig::new(Target::vertex("Idle")).with(Vertex::choice(
        "Pick",
        [Branch::to(Target::vertex("Inner").with_effect("Chosen"))],
    ));
    let answers = rig.event(&[("Idle", to_plain("Pick"))]);
    let mut model = rig.started();

    let step = model.handle(answers);

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        [
            event("Idle"),
            exit("Idle"),
            choice("Pick"),
            effect("Chosen"),
            entry("Outer"),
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
