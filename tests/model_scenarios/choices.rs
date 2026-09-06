//! Transitions that go to a choice: the choice function runs after the exits and
//! the effect of the incoming segment, and the segment that it returns runs with
//! the choice as its source.
//!
//! A choice picks its branch from the counter of the machine. The effect
//! `Taken` adds one to the counter where a scenario needs the choice to see an
//! effect.

use crate::model::{Answer, Branch, Counting, Response, Target, Vertex};
use crate::rig::{Rig, active, choice, effect, entry, event, exit, to};

/// The hierarchy with the choice `InInner` in `Inner`, which returns `target`.
fn with_inner_choice(rig: Rig, target: Target) -> Rig {
    rig.with(Vertex::choice("InInner", [Branch::to(target)]).inside("Inner"))
}

// MARK: Segments inside and outside of the composite state of the choice

#[test]
fn choice_in_a_composite_state_continues_inside_it_without_the_behaviors_of_the_composite_state() {
    let mut rig = with_inner_choice(
        Rig::new(Target::vertex("Deep")),
        Target::vertex("Beside").with_effect("Chosen"),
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
            effect("Chosen"),
            entry("Beside"),
        ]
    );
    assert_eq!(
        model.configuration().cloned(),
        active(&["Outer", "Inner", "Beside"])
    );
}

#[test]
fn choice_that_leaves_its_composite_state_exits_it_after_the_choice_function_and_before_the_effect()
{
    let mut rig = with_inner_choice(
        Rig::new(Target::vertex("Deep")),
        Target::vertex("Shallow").with_effect("Chosen"),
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
            entry("Shallow"),
        ]
    );
    assert_eq!(
        model.configuration().cloned(),
        active(&["Outer", "Shallow"])
    );
}

// MARK: Data that the effect changed

/// The initial leaf is `Idle`. The choice `Pick` goes to `Aux` if the counter
/// is at least one, and to `Shallow` otherwise. The effect `Taken` counts, and
/// the effect `Chosen` does not.
fn counting_pick() -> Rig {
    Rig::new(Target::vertex("Idle"))
        .counting("Taken", Counting::Add(1))
        .with(Vertex::choice(
            "Pick",
            [
                Branch::to(Target::vertex("Aux")).with_counter_at_least(1),
                Branch::to(Target::vertex("Shallow")),
            ],
        ))
}

#[test]
fn choice_function_picks_its_branch_from_the_data_that_the_incoming_effect_changed() {
    let mut taken_rig = counting_pick();
    let taken_answers = taken_rig.event(&[("Idle", to("Pick"))]);
    let mut taken_model = taken_rig.started();
    let mut chosen_rig = counting_pick();
    let chosen_answers = chosen_rig.event(&[(
        "Idle",
        Answer::Transition(Target::vertex("Pick").with_effect("Chosen")),
    )]);
    let mut chosen_model = chosen_rig.started();

    let taken = taken_model.handle(taken_answers);
    let chosen = chosen_model.handle(chosen_answers);

    assert_eq!(taken.result, Ok(Response::Transitioned));
    assert_eq!(chosen.result, Ok(Response::Transitioned));
    assert_eq!(
        taken.trace,
        [
            event("Idle"),
            exit("Idle"),
            effect("Taken"),
            choice("Pick"),
            entry("Side"),
            entry("Aux"),
        ]
    );
    assert_eq!(
        chosen.trace,
        [
            event("Idle"),
            exit("Idle"),
            effect("Chosen"),
            choice("Pick"),
            entry("Outer"),
            entry("Shallow"),
        ]
    );
    assert_eq!(
        taken_model.configuration().cloned(),
        active(&["Side", "Aux"])
    );
    assert_eq!(
        chosen_model.configuration().cloned(),
        active(&["Outer", "Shallow"])
    );
}
