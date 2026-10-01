//! Deep history, and history after an exit from a final state.
//!
//! The scenarios use the hierarchy and the helpers of [`crate::history`].

use crate::history::{configuration, exited_from, exited_through, moved};
use crate::model::HistoryKind;
use crate::rig::{active, effect, entry, event, exit};

use HistoryKind::{Deep, Shallow};

// MARK: Deep history

#[test]
fn deep_history_restores_a_leaf_two_levels_below_without_any_initial_transition() {
    let (mut model, resume) = exited_from(Deep, false, "Beside", "Outer");

    let trace = moved(&mut model, resume);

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

#[test]
fn deep_history_restores_a_leaf_directly_in_the_composite_state() {
    let (mut model, resume) = exited_from(Deep, false, "Shallow", "Outer");

    let trace = moved(&mut model, resume);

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
    assert_eq!(configuration(&model), active(&["Outer", "Shallow"]));
}

#[test]
fn deep_history_enters_the_inner_composite_state_by_default_after_a_final_state_exited() {
    let (mut model, resume) = exited_through(Deep, false, "Over", "Outer", "Outer");

    let trace = moved(&mut model, resume);

    // The record of `Outer` holds the final state `Over` of `Inner`. The final
    // state is not restored, so `Inner` is the target. It is entered by default
    // and runs its initial transition.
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

// MARK: Exit from a final state directly in the composite state

#[test]
fn history_of_either_kind_after_exit_from_a_final_state_enters_the_composite_state_by_default() {
    for kind in [Shallow, Deep] {
        let (mut model, resume) = exited_through(kind, false, "Finished", "Side", "Side");

        let trace = moved(&mut model, resume);

        assert_eq!(
            trace,
            [
                event("Idle"),
                exit("Idle"),
                effect("Taken"),
                entry("Side"),
                entry("Aux"),
            ],
            "{kind:?}"
        );
        assert_eq!(configuration(&model), active(&["Side", "Aux"]));
    }
}

#[test]
fn history_of_either_kind_after_exit_from_a_final_state_enters_the_default_history_target() {
    for kind in [Shallow, Deep] {
        let (mut model, resume) = exited_through(kind, true, "Finished", "Side", "Side");

        let trace = moved(&mut model, resume);

        assert_eq!(
            trace,
            [
                event("Idle"),
                exit("Idle"),
                effect("Taken"),
                entry("Side"),
                effect("Chosen"),
                entry("Aux"),
            ],
            "{kind:?}"
        );
        assert_eq!(configuration(&model), active(&["Side", "Aux"]));
    }
}
