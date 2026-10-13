//! The records of a transition whose entry reaches a choice after the first
//! segment.
//!
//! The target of the first segment can be a composite state or a history
//! target. The entry that follows runs an initial transition, or the default
//! history target, and this target can be a choice. The choice function runs
//! after the exit of the leaf, and the segment that it returns can leave a
//! composite state that the first segment kept. The step records the leaf in
//! each composite state with history that contains it, as it does for a choice
//! that is the target itself.
//!
//! The hierarchy is that of [`crate::history`] with deep history in every
//! composite state. The choice `Leave` lies in the composite state that names
//! it as its entry, and it returns `Idle` with the effect `Chosen`.

use crate::history::{configuration, go, hierarchy, moved, to_history};
use crate::model::{Answer, Branch, Call, Failure, HistoryKind, Target, Vertex};
use crate::rig::{active, choice, effect, entry, event, exit, to, to_plain};

use HistoryKind::Deep;

/// Returns the choice `Leave` in the composite state `parent`.
fn leave_choice(parent: &'static str) -> Vertex {
    let idle = Target::vertex("Idle").with_effect("Chosen");

    Vertex::choice("Leave", [Branch::to(idle)]).inside(parent)
}

/// Returns the trace of the transition to `Outer` that restores the leaf
/// `leaf` below `Outer`, from `Idle`.
fn restored_trace(leaf: &'static str) -> Vec<Call> {
    vec![
        event("Idle"),
        exit("Idle"),
        effect("Taken"),
        entry("Outer"),
        entry("Inner"),
        entry(leaf),
    ]
}

#[test]
fn a_composite_state_whose_initial_transition_is_a_choice_records_the_composite_states_that_stay() {
    let mut rig = hierarchy(Deep, false)
        .with(leave_choice("Inner"))
        .with_initial_of("Inner", Target::vertex("Leave"));
    let first = go(&mut rig, "Idle", "Beside");
    let through = rig.event(&[("Beside", to_plain("Inner"))]);
    let restore = to_history(&mut rig, "Outer");
    let mut model = rig.started();

    moved(&mut model, first);

    let trace = moved(&mut model, through);

    // The first segment exits `Inner` and keeps `Outer`. The initial
    // transition of `Inner` goes to a choice that leaves both.
    assert_eq!(
        trace,
        [
            event("Beside"),
            exit("Beside"),
            exit("Inner"),
            entry("Inner"),
            choice("Leave"),
            exit("Inner"),
            exit("Outer"),
            effect("Chosen"),
            entry("Idle"),
        ]
    );

    // `Outer` recorded the leaf `Beside`. Without this record, the restoration
    // enters `Outer` by default and runs into the choice again.
    let trace = moved(&mut model, restore);

    assert_eq!(trace, restored_trace("Beside"));
    assert_eq!(configuration(&model), active(&["Outer", "Inner", "Beside"]));
}

#[test]
fn a_chain_of_initial_transitions_that_ends_at_a_choice_records_the_composite_states_that_stay() {
    let mut rig = hierarchy(Deep, false)
        .with(
            Vertex::composite("Relay", Target::vertex("Burrow"))
                .inside("Outer")
                .with_entry()
                .with_exit(),
        )
        .with(
            Vertex::composite("Burrow", Target::vertex("Leave"))
                .inside("Relay")
                .with_entry()
                .with_exit(),
        )
        .with(leave_choice("Burrow"));
    let first = go(&mut rig, "Idle", "Beside");
    let through = rig.event(&[("Beside", to_plain("Relay"))]);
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
            entry("Relay"),
            entry("Burrow"),
            choice("Leave"),
            exit("Burrow"),
            exit("Relay"),
            exit("Outer"),
            effect("Chosen"),
            entry("Idle"),
        ]
    );

    let trace = moved(&mut model, restore);

    assert_eq!(trace, restored_trace("Beside"));
}

#[test]
fn a_history_target_whose_default_history_target_is_a_choice_records_the_composite_states_that_stay()
 {
    let mut rig = hierarchy(Deep, false)
        .with_history_of("Inner", Deep, Some(Target::vertex("Leave")))
        .with(leave_choice("Inner"));
    let first = go(&mut rig, "Idle", "Over");
    let again = rig.event(&[("Inner", Answer::Transition(Target::history("Inner")))]);
    let restore = to_history(&mut rig, "Outer");
    let mut model = rig.started();

    moved(&mut model, first);

    // The leaf is the final state `Over` of `Inner`. The step exits `Inner`
    // and enters its history, so the restoration takes the default history
    // target, which is the choice.
    let trace = moved(&mut model, again);

    assert_eq!(
        trace,
        [
            event("Inner"),
            exit("Inner"),
            entry("Inner"),
            choice("Leave"),
            exit("Inner"),
            exit("Outer"),
            effect("Chosen"),
            entry("Idle"),
        ]
    );

    // `Outer` recorded the final state `Over`. Deep history enters `Inner` by
    // default for a final state below `Outer`.
    let trace = moved(&mut model, restore);

    assert_eq!(
        trace,
        [
            event("Idle"),
            exit("Idle"),
            effect("Taken"),
            entry("Outer"),
            entry("Inner"),
            effect("InnerInitial"),
            entry("Deep"),
        ]
    );
    assert_eq!(configuration(&model), active(&["Outer", "Inner", "Deep"]));
}

#[test]
fn a_history_target_of_a_composite_state_that_does_not_contain_the_leaf_records_the_leaf() {
    let mut rig = hierarchy(Deep, false)
        .with_history_of("Inner", Deep, Some(Target::vertex("Leave")))
        .with(leave_choice("Inner"));
    let first = go(&mut rig, "Idle", "Shallow");
    let through = rig.event(&[("Shallow", Answer::Transition(Target::history("Inner")))]);
    let restore = to_history(&mut rig, "Outer");
    let mut model = rig.started();

    moved(&mut model, first);

    // `Inner` has no record, and the step cannot know this from the leaf, so
    // `Outer` records the leaf before the choice leaves it.
    let trace = moved(&mut model, through);

    assert_eq!(
        trace,
        [
            event("Shallow"),
            exit("Shallow"),
            entry("Inner"),
            choice("Leave"),
            exit("Inner"),
            exit("Outer"),
            effect("Chosen"),
            entry("Idle"),
        ]
    );

    let trace = moved(&mut model, restore);

    assert_eq!(
        trace,
        [
            event("Idle"),
            exit("Idle"),
            effect("Taken"),
            entry("Outer"),
            entry("Shallow"),
        ]
    );
}

#[test]
fn a_composite_state_without_a_choice_in_its_entry_leaves_the_composite_states_that_stay_unrecorded()
 {
    let mut rig = hierarchy(Deep, false).recovering(Target::vertex("Idle"));
    let first = go(&mut rig, "Idle", "Beside");
    let through = rig.event(&[("Beside", to("Inner"))]);
    let restore = to_history(&mut rig, "Outer");
    let mut model = rig.started();

    moved(&mut model, first);
    model.arm(effect("Taken"));

    // The effect fails after the exit of `Inner`, and the machine recovers in
    // `Idle`. `Outer` stayed active in the first segment and no choice
    // follows, so `Outer` made no record.
    let failed = model.handle(through);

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
            event("Beside"),
            exit("Beside"),
            exit("Inner"),
            effect("Taken"),
            Call::recovery(),
            entry("Idle"),
        ]
    );

    model.disarm();

    let trace = moved(&mut model, restore);

    assert_eq!(
        trace,
        [
            event("Idle"),
            exit("Idle"),
            effect("Taken"),
            entry("Outer"),
            effect("OuterInitial"),
            entry("Inner"),
            effect("InnerInitial"),
            entry("Deep"),
        ]
    );
    assert_eq!(configuration(&model), active(&["Outer", "Inner", "Deep"]));
}
