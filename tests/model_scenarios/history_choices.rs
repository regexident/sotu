//! The records of a transition that goes through a choice.
//!
//! The choice function runs after the exit of the leaf, and the segment that it
//! returns can leave composite states that the first segment did not leave.
//! Each composite state that the transition leaves records the leaf that was
//! active when the transition began. A composite state that stays active
//! records nothing.
//!
//! The hierarchy is that of [`crate::history`] with deep history in every
//! composite state and no default history targets.

use crate::history::{configuration, go, hierarchy, leave, moved, to_history};
use crate::model::{Answer, Branch, HistoryKind, Target, Vertex};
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
fn a_transition_through_a_choice_records_nothing_in_a_composite_state_that_stays_active() {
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

    // `Outer` did not exit during the choice, so it still holds the record
    // `Shallow` of the second event and not the leaf `Beside`.
    let trace = moved(&mut model, restore);

    assert_eq!(
        trace,
        [
            event("Shallow"),
            exit("Shallow"),
            effect("Taken"),
            entry("Shallow"),
        ]
    );
    assert_eq!(configuration(&model), active(&["Outer", "Shallow"]));
}
