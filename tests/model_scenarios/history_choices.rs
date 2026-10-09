//! The records of a transition that goes through a choice.
//!
//! The choice function runs after the exit of the leaf, and the segment that it
//! returns can leave composite states that the first segment did not leave.
//! The step records the leaf that was active when it began in each composite
//! state with history that contains the leaf, when the exit behavior of the
//! leaf has returned. This includes a composite state that stays active.
//!
//! The hierarchy is that of [`crate::history`] with deep history in every
//! composite state and no default history targets.

use crate::history::{configuration, go, hierarchy, leave, moved, to_history};
use crate::model::{Answer, Branch, Call, Failure, HistoryKind, Target, Vertex};
use crate::rig::{Rig, active, choice, effect, entry, event, exit, to};

use HistoryKind::Deep;

/// Returns the hierarchy with deep history and three choices. `Pick` is in the
/// top region and `InInner` is in `Inner`. Both return `Idle` with the effect
/// `Chosen`. `InOuter` is in `Outer` and returns `Shallow` with the same
/// effect.
fn through_choices() -> Rig {
    let idle = Target::vertex("Idle").with_effect("Chosen");

    hierarchy(Deep, false)
        .with(Vertex::choice("Pick", [Branch::to(idle)]))
        .with(Vertex::choice("InInner", [Branch::to(idle)]).inside("Inner"))
        .with(
            Vertex::choice(
                "InOuter",
                [Branch::to(Target::vertex("Shallow").with_effect("Chosen"))],
            )
            .inside("Outer"),
        )
}

#[test]
fn a_transition_through_a_choice_records_the_leaf_in_each_composite_state_that_it_exits() {
    let mut rig = through_choices();
    let first = go(&mut rig, "Idle", "Beside");
    let through = rig.event(&[("Beside", to("Pick"))]);
    let restore = to_history(&mut rig, "Outer");
    let mut model = rig.started();

    moved(&mut model, first);

    let trace = moved(&mut model, through);

    assert_eq!(
        trace,
        [
            event("Beside"),
            exit("Beside"),
            exit("Inner"),
            exit("Outer"),
            effect("Taken"),
            choice("Pick"),
            effect("Chosen"),
            entry("Idle"),
        ]
    );

    moved(&mut model, restore);

    assert_eq!(configuration(&model), active(&["Outer", "Inner", "Beside"]));
}

#[test]
fn a_choice_that_leaves_composite_states_after_the_exit_of_the_leaf_records_the_leaf_in_each() {
    let mut rig = through_choices();
    let first = go(&mut rig, "Idle", "Beside");
    let through = rig.event(&[("Beside", to("InInner"))]);
    let restore = to_history(&mut rig, "Outer");
    let mut model = rig.started();

    moved(&mut model, first);

    let trace = moved(&mut model, through);

    // The choice lies in `Inner`, so the choice function runs before the exit
    // of `Inner` and `Outer`. The leaf is already exited at that time.
    assert_eq!(
        trace,
        [
            event("Beside"),
            exit("Beside"),
            effect("Taken"),
            choice("InInner"),
            exit("Inner"),
            exit("Outer"),
            effect("Chosen"),
            entry("Idle"),
        ]
    );

    moved(&mut model, restore);

    assert_eq!(configuration(&model), active(&["Outer", "Inner", "Beside"]));
}

#[test]
fn a_transition_through_a_choice_records_the_leaf_in_a_composite_state_that_stays_active() {
    let mut rig = through_choices();
    let first = go(&mut rig, "Idle", "Shallow");
    let second = leave(&mut rig, "Shallow");
    let third = go(&mut rig, "Idle", "Beside");
    let through = rig.event(&[("Beside", to("InOuter"))]);
    let restore = rig.event(&[(
        "Shallow",
        Answer::Transition(Target::history("Outer").with_effect("Taken")),
    )]);
    let mut model = rig.started();

    moved(&mut model, first);
    moved(&mut model, second);
    moved(&mut model, third);
    moved(&mut model, through);

    assert_eq!(configuration(&model), active(&["Outer", "Shallow"]));

    // `Outer` did not exit during the choice, and it holds the leaf `Beside` of
    // that step, not the record `Shallow` of the second event.
    let trace = moved(&mut model, restore);

    assert_eq!(
        trace,
        [
            event("Shallow"),
            exit("Shallow"),
            effect("Taken"),
            entry("Inner"),
            entry("Beside"),
        ]
    );
    assert_eq!(configuration(&model), active(&["Outer", "Inner", "Beside"]));
}

#[test]
fn record_of_a_choice_that_stays_inside_the_composite_state_survives_a_failed_step() {
    let mut rig = through_choices().recovering(Target::vertex("Idle"));
    let first = go(&mut rig, "Idle", "Beside");
    let through = rig.event(&[("Beside", to("InOuter"))]);
    let restore = to_history(&mut rig, "Outer");
    let mut model = rig.started();

    moved(&mut model, first);
    model.arm(effect("Chosen"));

    // The choice `InOuter` returns `Shallow`, which lies in `Outer`, so `Outer`
    // stays active. The effect of the returned target fails.
    let failed = model.handle(through);

    assert_eq!(
        failed.result,
        Err(Failure::Execution {
            error: effect("Chosen"),
            recovered: true
        })
    );
    assert_eq!(
        failed.trace,
        [
            event("Beside"),
            exit("Beside"),
            exit("Inner"),
            effect("Taken"),
            choice("InOuter"),
            effect("Chosen"),
            Call::recovery(),
            entry("Idle"),
        ]
    );
    assert_eq!(configuration(&model), active(&["Idle"]));

    model.disarm();

    // The step recorded `Outer` before the choice function ran. The failure
    // keeps the record, and the history target restores it.
    let trace = moved(&mut model, restore);

    assert_eq!(
        trace,
        [
            event("Idle"),
            exit("Idle"),
            effect("Taken"),
            entry("Outer"),
            entry("Inner"),
            entry("Beside"),
        ]
    );
    assert_eq!(configuration(&model), active(&["Outer", "Inner", "Beside"]));
}
