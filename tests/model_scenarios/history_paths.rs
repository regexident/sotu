//! What exits record and what history targets restore when the source is an
//! active composite state or a descendant, and when records end.
//!
//! The hierarchy is that of [`crate::history`] with deep history in every
//! composite state and no default history targets. A scenario moves the machine
//! to a leaf and away from it, so that the exit records the leaf, and then
//! sends an event that goes to a history target.

use crate::history::{configuration, go, hierarchy, leave, moved, to_history};
use crate::model::{Answer, Call, Failure, HistoryKind, Target};
use crate::rig::{active, effect, entry, event, exit};

use HistoryKind::Deep;

// MARK: Source in the composite state

#[test]
fn local_transition_of_a_composite_state_to_its_own_history_restores_the_active_leaf() {
    let mut rig = hierarchy(Deep, false);
    let first = go(&mut rig, "Idle", "Beside");
    let second = leave(&mut rig, "Beside");
    let third = go(&mut rig, "Idle", "Shallow");
    let local = rig.event(&[(
        "Outer",
        Answer::LocalTransition(Target::history("Outer").with_effect("Taken")),
    )]);
    let mut model = rig.started();

    moved(&mut model, first);
    moved(&mut model, second);
    moved(&mut model, third);

    let trace = moved(&mut model, local);

    // `Outer` does not exit, but the history target records it with the leaf
    // `Shallow` that was active when the step began. The restoration enters
    // this leaf and not the record `Beside` of the last exit.
    assert_eq!(
        trace,
        [
            event("Shallow"),
            event("Outer"),
            exit("Shallow"),
            effect("Taken"),
            entry("Shallow"),
        ]
    );
    assert_eq!(configuration(&model), active(&["Outer", "Shallow"]));
}

#[test]
fn transition_of_a_descendant_to_the_history_of_an_active_composite_state_restores_its_leaf() {
    let mut rig = hierarchy(Deep, false);
    let first = go(&mut rig, "Idle", "Shallow");
    let second = leave(&mut rig, "Shallow");
    let third = go(&mut rig, "Idle", "Beside");
    let up = rig.event(&[(
        "Beside",
        Answer::Transition(Target::history("Outer").with_effect("Taken")),
    )]);
    let mut model = rig.started();

    moved(&mut model, first);
    moved(&mut model, second);
    moved(&mut model, third);

    let trace = moved(&mut model, up);

    // `Outer` stays active, and the history target records it with the leaf
    // `Beside`. The restoration enters `Beside` again, and not the record
    // `Shallow` of the last exit of `Outer`.
    assert_eq!(
        trace,
        [
            event("Beside"),
            exit("Beside"),
            exit("Inner"),
            effect("Taken"),
            entry("Inner"),
            entry("Beside"),
        ]
    );
    assert_eq!(configuration(&model), active(&["Outer", "Inner", "Beside"]));
}

#[test]
fn external_transition_of_a_composite_state_to_its_own_history_restores_the_leaf_of_that_exit() {
    let mut rig = hierarchy(Deep, false);
    let first = go(&mut rig, "Idle", "Shallow");
    let second = leave(&mut rig, "Shallow");
    let third = go(&mut rig, "Idle", "Beside");
    let external = rig.event(&[(
        "Outer",
        Answer::Transition(Target::history("Outer").with_effect("Taken")),
    )]);
    let mut model = rig.started();

    moved(&mut model, first);
    moved(&mut model, second);
    moved(&mut model, third);

    let trace = moved(&mut model, external);

    // `Outer` exits and enters again. Its exit replaces the old record
    // `Shallow` with `Beside`, and the restoration reads that record.
    assert_eq!(
        trace,
        [
            event("Beside"),
            event("Inner"),
            event("Outer"),
            exit("Beside"),
            exit("Inner"),
            exit("Outer"),
            effect("Taken"),
            entry("Outer"),
            entry("Inner"),
            entry("Beside"),
        ]
    );
    assert_eq!(configuration(&model), active(&["Outer", "Inner", "Beside"]));
}

// MARK: Records of nested composite states

#[test]
fn the_history_of_each_nested_composite_state_restores_its_own_record() {
    let mut rig = hierarchy(Deep, false);
    let first = go(&mut rig, "Idle", "Beside");
    let second = go(&mut rig, "Beside", "Shallow");
    let third = leave(&mut rig, "Shallow");
    let outer = to_history(&mut rig, "Outer");
    let fourth = leave(&mut rig, "Shallow");
    let inner = to_history(&mut rig, "Inner");
    let mut model = rig.started();

    moved(&mut model, first);

    // `Inner` exits and records `Beside`. `Outer` stays active.
    moved(&mut model, second);

    // `Outer` exits and records `Shallow`.
    moved(&mut model, third);

    let trace = moved(&mut model, outer);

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

    // The restoration of `Outer` leaves the record of `Inner` as it is.
    moved(&mut model, fourth);

    let trace = moved(&mut model, inner);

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
fn a_restoration_consumes_the_record_and_nothing_records_it_again_before_the_next_exit() {
    let mut rig = hierarchy(Deep, false).recovering(Target::vertex("Idle"));
    let first = go(&mut rig, "Idle", "Beside");
    let second = leave(&mut rig, "Beside");
    let restore = to_history(&mut rig, "Outer");
    let failing = rig.event(&[(
        "Beside",
        Answer::Transition(Target::vertex("Deep").with_effect("Chosen")),
    )]);
    let mut model = rig.started();

    moved(&mut model, first);
    moved(&mut model, second);
    moved(&mut model, restore);

    assert_eq!(configuration(&model), active(&["Outer", "Inner", "Beside"]));

    // The effect of this transition fails after `Beside` exited. The
    // transition exits no composite state and the recovery function drops the
    // others without an exit, so nothing records `Outer`. Its record is gone
    // since the restoration.
    model.arm(effect("Chosen"));

    let failed = model.handle(failing);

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
            effect("Chosen"),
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

// MARK: Life of a record

#[test]
fn a_failing_exit_behavior_of_the_leaf_keeps_the_record_that_the_step_made_before_it() {
    let mut rig = hierarchy(Deep, false).recovering(Target::vertex("Idle"));
    let first = go(&mut rig, "Idle", "Beside");
    let second = leave(&mut rig, "Beside");
    let restore = to_history(&mut rig, "Outer");
    let mut model = rig.started();

    moved(&mut model, first);
    model.arm(exit("Beside"));

    let failed = model.handle(second);

    assert_eq!(
        failed.result,
        Err(Failure::Execution {
            error: exit("Beside"),
            recovered: true
        })
    );
    assert_eq!(
        failed.trace,
        [
            event("Beside"),
            exit("Beside"),
            Call::recovery(),
            entry("Idle")
        ]
    );
    model.disarm();

    // The step recorded `Outer` and `Inner` before the exit behavior of the
    // leaf ran, and the failure keeps the records.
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

#[test]
fn reset_empties_the_records_of_every_composite_state() {
    let mut rig = hierarchy(Deep, false);
    let first = go(&mut rig, "Idle", "Beside");
    let second = leave(&mut rig, "Beside");
    let restore = to_history(&mut rig, "Outer");
    let mut model = rig.started();

    moved(&mut model, first);
    moved(&mut model, second);

    assert_eq!(model.reset().result, Ok(()));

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

#[test]
fn a_machine_that_starts_at_a_configuration_has_empty_history() {
    let mut rig = hierarchy(Deep, false);
    let first = go(&mut rig, "Idle", "Beside");
    let second = leave(&mut rig, "Beside");
    let restore = to_history(&mut rig, "Outer");
    let mut model = rig.started();

    moved(&mut model, first);
    moved(&mut model, second);
    model.start_at(&crate::model::Configuration::of(&["Idle"]));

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
