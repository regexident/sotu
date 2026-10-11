//! The records of a transition whose entry reaches a choice after the first
//! segment.
//!
//! The target of the first segment can be a composite state. The entry that
//! follows runs the initial transition of this composite state, and this target
//! can be a choice. The choice function runs after the exit of the leaf, and the
//! segment that it returns can leave a composite state that the first segment
//! kept. The step records the leaf in each composite state with history that
//! contains it, as it does for a choice that is the target itself.
//!
//! The hierarchy is that of [`crate::history`] with deep history in every
//! composite state. The choice `Leave` lies in the composite state that names
//! it as its entry, and it returns `Idle` with the effect `Chosen`.

use crate::history::{configuration, go, hierarchy, moved, to_history};
use crate::model::{Branch, Call, HistoryKind, Target, Vertex};
use crate::rig::{active, choice, effect, entry, event, exit, to_plain};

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
