//! Tests that show that the property tests of the `composition` fixture reach
//! the exit cases.
//!
//! A property test that passes does not show that a case occurred. The tests in
//! this module give the evidence in two ways. A fixed sequence of events takes
//! each case in turn. The model and each parent must agree on each step, and the
//! test asserts that the sequence reached its case. A deterministic corpus of the
//! random sequences that the property tests draw must contain each case a number
//! of times.

use proptest::strategy::{Strategy, ValueTree};
use proptest::test_runner::TestRunner;
use proptest_state_machine::{ReferenceStateMachine, StateMachineTest};

use super::description::description;
use super::{
    AwaitableGenerated, AwaitableGeneratedRecovering, CLUSTER, G_BAIL, G_CHUTE, G_FINISH, G_PICK,
    G_QUIT, G_STEP, G_STOP, GO_ALPHA, GO_BETA, GO_DELTA, GO_EPSILON, GO_GAMMA, GO_ZETA, Generated,
    GeneratedRecovering, HOME, M_NEXT, M_PICK, M_RELAY, N_STEP, RECALL, REOPEN, VIA_ALPHA,
    VIA_GAMMA,
};
use crate::awaitable::AwaitableSubject;
use crate::drive::Drive;
use crate::harness::{
    FAIL_CHOICE, FAIL_ENTRY, FAIL_EXIT, FAIL_SUBMACHINE_EXIT, GUARD_A, GUARD_B, GUARD_C, GUARD_D,
    Input, ONLY_COMPOSITE, ONLY_SIMPLE,
};
use crate::model::{Call, Description, Destination, Event, Failure, Response, Step};
use crate::reference::{Expected, Last, Move, Reference};
use crate::subject::{Fixture, Run, Subject};

// MARK: Fixed sequences

fn send(kind: u32, bits: u32) -> Move {
    Move::Send(Input { kind, bits })
}

/// Returns the initial state of the model of the fixture `F`.
fn initial<F: Fixture>() -> Expected {
    let mut runner = TestRunner::deterministic();
    let Ok(tree) = Reference::<F>::init_state().new_tree(&mut runner) else {
        panic!("the initial state of the reference has no value");
    };

    tree.current()
}

/// Runs `moves` on the subject `S` and on the model, and checks after each move
/// what a property test checks. Returns the steps of the model for the events.
fn replay<S: Run>(moves: &[Move]) -> Vec<Step<Response, Failure>> {
    let mut expected = initial::<S::Fixture>();
    let mut subject = Drive::<S>::init_test(&expected);
    let mut steps = Vec::new();

    for step in moves {
        expected = Reference::<S::Fixture>::apply(expected, step);
        subject = Drive::<S>::apply(subject, &expected, step.clone());

        Drive::<S>::check_invariants(&subject, &expected);

        if let Last::Handled(handled) = &expected.last {
            steps.push(handled.clone());
        }
    }

    steps
}

/// Runs `moves` on both modes and both parents of the fixture, and returns the
/// steps of the model. The four parents give the same steps.
fn steps(moves: &[Move]) -> Vec<Step<Response, Failure>> {
    let steps = replay::<Subject<Generated>>(moves);

    assert_eq!(replay::<Subject<GeneratedRecovering>>(moves), steps);
    assert_eq!(replay::<AwaitableSubject<AwaitableGenerated>>(moves), steps);
    assert_eq!(
        replay::<AwaitableSubject<AwaitableGeneratedRecovering>>(moves),
        steps
    );

    steps
}

#[test]
fn a_choice_of_a_grandchild_that_picks_the_exit_point_runs_the_exits_of_both_submachine_states() {
    let steps = steps(&[send(GO_DELTA, 0), send(N_STEP, 0), send(M_PICK, GUARD_C)]);

    assert_eq!(steps[2].result, Ok(Response::Transitioned));
    assert!(steps[2].trace.contains(&Call::choice("Select")));
    assert!(leaves_delta_from_a_nest(&steps[2].trace), "{:?}", steps[2]);
}

#[test]
fn a_choice_of_a_grandchild_that_picks_the_exit_point_can_end_in_a_terminate_target() {
    let steps = steps(&[
        send(GO_DELTA, 0),
        send(N_STEP, 0),
        send(M_PICK, GUARD_C | GUARD_D),
    ]);

    assert_eq!(steps[2].result, Ok(Response::Terminated));
    assert!(steps[2].trace.contains(&Call::choice("Select")));
    assert!(leaves_delta_from_a_nest(&steps[2].trace), "{:?}", steps[2]);
}

#[test]
fn a_completion_function_of_a_grandchild_that_answers_the_exit_point_runs_the_exits_of_both_submachine_states()
 {
    let steps = steps(&[send(GO_DELTA, 0), send(N_STEP, 0), send(M_RELAY, GUARD_B)]);

    assert_eq!(steps[2].result, Ok(Response::Transitioned));
    assert!(leaves_bite_directly(&steps[2].trace), "{:?}", steps[2]);
    assert!(leaves_delta_from_a_nest(&steps[2].trace), "{:?}", steps[2]);
}

#[test]
fn a_completion_function_of_a_grandchild_that_answers_a_choice_with_the_exit_point_runs_the_exits_of_both_submachine_states()
 {
    let steps = steps(&[
        send(GO_DELTA, 0),
        send(N_STEP, 0),
        send(M_RELAY, GUARD_A | GUARD_C),
    ]);

    assert_eq!(steps[2].result, Ok(Response::Transitioned));
    assert!(
        contains_run(
            &steps[2].trace,
            &[
                Call::completion("Bite"),
                Call::exit("Bite"),
                Call::effect("Taken"),
                Call::choice("Select"),
            ]
        ),
        "{:?}",
        steps[2]
    );
    assert!(leaves_delta_from_a_nest(&steps[2].trace), "{:?}", steps[2]);
}

#[test]
fn a_completion_function_of_a_grandchild_that_answers_the_exit_point_can_end_in_a_terminate_target()
{
    let steps = steps(&[
        send(GO_DELTA, 0),
        send(N_STEP, 0),
        send(M_RELAY, GUARD_B | GUARD_D),
    ]);

    assert_eq!(steps[2].result, Ok(Response::Terminated));
    assert!(leaves_bite_directly(&steps[2].trace), "{:?}", steps[2]);
    assert!(leaves_delta_from_a_nest(&steps[2].trace), "{:?}", steps[2]);
}

#[test]
fn a_continuation_that_maps_to_terminate_exits_the_child_and_the_submachine_state_only() {
    let steps = steps(&[send(GO_ALPHA, 0), send(G_BAIL, 0)]);

    assert_eq!(steps[1].result, Ok(Response::Terminated));
    assert!(
        contains_run(
            &steps[1].trace,
            &[
                Call::effect("Bailed"),
                Call::exit("Alpha"),
                Call::effect("Continued"),
            ]
        ),
        "{:?}",
        steps[1]
    );
    // The record of the child drops when the run ends.
    assert!(
        contains_run(
            &steps[1].trace,
            &[Call::effect("Continued"), Call::dropped("Leaf", 3)]
        ),
        "{:?}",
        steps[1]
    );
    // `Group` contains `Alpha` and does not exit.
    assert!(!steps[1].trace.contains(&Call::exit("Group")));
}

#[test]
fn a_continuation_that_maps_to_terminate_after_a_choice_of_the_child_exits_no_composite_state() {
    let steps = steps(&[send(GO_ALPHA, 0), send(G_PICK, GUARD_C | GUARD_D)]);

    assert_eq!(steps[1].result, Ok(Response::Terminated));
    assert!(steps[1].trace.contains(&Call::choice("Pick")));
    // `Group` contains `Alpha` and does not exit.
    assert!(!steps[1].trace.contains(&Call::exit("Group")));
    // The record of the child drops when the run ends.
    assert!(
        contains_run(
            &steps[1].trace,
            &[Call::effect("Continued"), Call::dropped("Leaf", 3)]
        ),
        "{:?}",
        steps[1]
    );
}

#[test]
fn a_choice_of_the_parent_that_terminates_drops_the_records_of_its_fields_in_order() {
    // `Alpha` keeps a record with other data than the leaf of `Beta`.
    let steps = steps(&[
        send(GO_ALPHA, 0),
        send(G_STEP, 0),
        send(G_STEP, GUARD_B),
        send(HOME, 0),
        send(GO_BETA, 0),
        send(G_BAIL, GUARD_D),
    ]);

    // The parent has no exit point, so it does not keep `Beta`. The end of the
    // run drops the record of the field of `Alpha` before the one of `Beta`.
    assert_eq!(steps[5].result, Ok(Response::Terminated));
    assert_eq!(
        steps[5].trace,
        [
            Call::event("Leaf").with_data(3),
            Call::event("Region"),
            Call::exit("Leaf").with_data(3),
            Call::exit("Region"),
            Call::effect("Bailed"),
            Call::exit("Beta"),
            Call::choice("BetaFailed"),
            Call::effect("Continued"),
            Call::dropped("Leaf", GUARD_B),
            Call::dropped("Leaf", 3),
        ]
    );
}

#[test]
fn a_deep_history_restores_the_child_after_the_initial_transition_of_a_composite_state_left() {
    let steps = steps(&[
        send(GO_EPSILON, 0),
        send(G_STEP, 0),
        send(G_STEP, GUARD_B),
        send(G_CHUTE, 0),
        send(REOPEN, 0),
    ]);

    assert!(
        leaves_through_chute(&steps[3].trace, "Epsilon"),
        "{:?}",
        steps[3]
    );
    // The child keeps `Leaf` as its record, so the data does not drop.
    assert!(!steps[3].trace.contains(&Call::dropped("Leaf", GUARD_B)));
    assert!(restores_leaf(&steps[4].trace, GUARD_B), "{:?}", steps[4]);
}

#[test]
fn a_history_target_enters_the_submachine_state_by_default_after_a_direct_exit() {
    let steps = steps(&[send(GO_ALPHA, 0), send(G_QUIT, 0), send(RECALL, 0)]);

    // `Group` leaves with `Alpha` and records it.
    assert!(
        leaves_group_through_alpha(&steps[1].trace),
        "{:?}",
        steps[1]
    );
    assert!(!steps[1].trace.contains(&Call::choice("Pick")));
    assert_eq!(steps[2].result, Ok(Response::Transitioned));
    assert!(
        enters_alpha_by_default(&steps[2].trace, 3),
        "{:?}",
        steps[2]
    );
}

#[test]
fn a_history_target_enters_the_submachine_state_by_default_after_an_exit_that_a_choice_picked() {
    let steps = steps(&[
        send(GO_ALPHA, 0),
        send(G_PICK, GUARD_C | GUARD_B),
        send(RECALL, 0),
    ]);

    assert!(
        leaves_group_through_alpha(&steps[1].trace),
        "{:?}",
        steps[1]
    );
    assert!(steps[1].trace.contains(&Call::choice("Pick")));
    assert_eq!(steps[2].result, Ok(Response::Transitioned));
    assert!(
        enters_alpha_by_default(&steps[2].trace, 3),
        "{:?}",
        steps[2]
    );
}

#[test]
fn a_history_target_after_a_direct_exit_enters_the_submachine_state_by_default_in_the_same_step() {
    let steps = steps(&[send(GO_ALPHA, 0), send(G_QUIT, GUARD_C)]);

    assert_eq!(steps[1].result, Ok(Response::Transitioned));
    assert!(!steps[1].trace.contains(&Call::choice("Pick")));
    // The first segment of the transition leaves `Group` with `Alpha` and
    // records it. The choice of the parent then targets the history of `Group`.
    assert!(
        leaves_group_through_alpha(&steps[1].trace),
        "{:?}",
        steps[1]
    );
    assert!(
        enters_alpha_by_default(&steps[1].trace, 3),
        "{:?}",
        steps[1]
    );
}

#[test]
fn a_history_target_after_an_exit_that_a_choice_picked_enters_the_submachine_state_by_default() {
    let steps = steps(&[send(GO_ALPHA, 0), send(G_PICK, GUARD_C)]);

    assert_eq!(steps[1].result, Ok(Response::Transitioned));
    assert!(steps[1].trace.contains(&Call::choice("Pick")));
    assert!(
        leaves_group_through_alpha(&steps[1].trace),
        "{:?}",
        steps[1]
    );
    assert!(
        enters_alpha_by_default(&steps[1].trace, 3),
        "{:?}",
        steps[1]
    );
}

#[test]
fn a_deep_history_restores_the_child_at_the_leaf_that_it_had_when_the_parent_exited_it() {
    let steps = steps(&[
        send(GO_EPSILON, 0),
        send(G_STEP, 0),
        send(G_STEP, GUARD_B),
        send(HOME, 0),
        send(REOPEN, 0),
    ]);

    // The exit of `Epsilon` keeps the data of the leaf, so the data does not
    // drop.
    assert!(!steps[3].trace.contains(&Call::dropped("Leaf", GUARD_B)));
    assert!(restores_leaf(&steps[4].trace, GUARD_B), "{:?}", steps[4]);
}

#[test]
fn a_deep_history_restores_the_records_of_two_nested_submachine_states() {
    let steps = steps(&[
        send(GO_ZETA, 0),
        send(N_STEP, 0),
        send(M_NEXT, 0),
        send(HOME, 0),
        send(REOPEN, 0),
    ]);

    assert!(
        restores_a_later_leaf_of_the_mini(&steps[4].trace),
        "{:?}",
        steps[4]
    );
}

#[test]
fn a_record_that_is_a_final_state_in_the_top_region_of_the_child_restores_by_default() {
    let steps = steps(&[
        send(GO_EPSILON, 0),
        send(G_FINISH, 0),
        send(HOME, 0),
        send(REOPEN, 0),
    ]);

    assert!(enters_epsilon_by_default(&steps[3].trace), "{:?}", steps[3]);
}

#[test]
fn a_record_that_is_a_final_state_in_a_composite_state_restores_that_composite_state_by_default() {
    let steps = steps(&[
        send(GO_EPSILON, 0),
        send(G_STEP, 0),
        send(G_FINISH, 0),
        send(HOME, 0),
        send(REOPEN, 0),
    ]);

    // The initial transition of the child does not run, because `Region` is on
    // the way to the record.
    assert!(restores_a_final_record(&steps[4].trace), "{:?}", steps[4]);
}

#[test]
fn a_record_that_is_a_final_state_of_a_grandchild_restores_the_grandchild_by_default() {
    let steps = steps(&[
        send(GO_ZETA, 0),
        send(N_STEP, 0),
        send(M_NEXT, 0),
        send(M_NEXT, 0),
        send(HOME, 0),
        send(REOPEN, 0),
    ]);

    assert!(restores_a_final_record(&steps[5].trace), "{:?}", steps[5]);
}

#[test]
fn a_shallow_history_enters_alpha_by_default_and_drops_its_record() {
    let steps = steps(&[
        send(GO_ALPHA, 0),
        send(G_STEP, 0),
        send(G_STEP, GUARD_B),
        send(HOME, 0),
        send(RECALL, 0),
    ]);

    assert!(
        enters_alpha_by_default(&steps[4].trace, GUARD_B),
        "{:?}",
        steps[4]
    );
}

#[test]
fn a_record_that_a_recovery_discarded_restores_by_default() {
    let moves = [
        send(GO_EPSILON, 0),
        send(G_STEP, 0),
        send(HOME, 0),
        send(GO_EPSILON, 0),
        send(HOME, FAIL_EXIT),
        send(REOPEN, 0),
    ];
    let steps = replay::<Subject<GeneratedRecovering>>(&moves);

    assert_eq!(
        replay::<AwaitableSubject<AwaitableGeneratedRecovering>>(&moves),
        steps
    );
    assert_eq!(
        steps[4].result,
        Err(Failure::Execution {
            error: Call::exit("Leaf").with_data(3),
            recovered: true,
        })
    );
    assert!(enters_epsilon_by_default(&steps[5].trace), "{:?}", steps[5]);
}

#[test]
fn a_composite_exit_that_fails_on_the_way_to_a_choice_keeps_the_record_of_the_child() {
    // The leaf is in the top region of the child, so the first composite state
    // that exits is `Depot`.
    let moves = [
        send(GO_EPSILON, 0),
        send(G_STOP, 0),
        send(G_QUIT, FAIL_EXIT | ONLY_COMPOSITE),
        send(REOPEN, 0),
    ];
    let steps = replay::<Subject<GeneratedRecovering>>(&moves);

    assert_eq!(
        replay::<AwaitableSubject<AwaitableGeneratedRecovering>>(&moves),
        steps
    );
    assert_eq!(
        steps[2].result,
        Err(Failure::Execution {
            error: Call::exit("Depot"),
            recovered: true,
        })
    );
    assert!(
        contains_run(
            &steps[3].trace,
            &[Call::entry("Epsilon"), Call::entry("Rest")]
        ),
        "{:?}",
        steps[3]
    );
}

/// Returns the calls of the step that goes from `Idle` to the history of
/// `Depot`, up to the calls that restore the record of the submachine state.
fn reopening() -> Vec<Call> {
    vec![
        Call::event("Idle"),
        Call::exit("Idle"),
        Call::effect("Taken"),
        Call::entry("Depot"),
    ]
}

/// Returns the calls of `reopening` followed by `restored`.
fn reopened(restored: &[Call]) -> Vec<Call> {
    let mut calls = reopening();

    calls.extend_from_slice(restored);

    calls
}

#[test]
fn a_child_records_nothing_if_the_exit_behavior_of_its_leaf_fails() {
    let moves = [
        send(GO_ALPHA, 0),
        send(G_STEP, 0),
        send(HOME, FAIL_EXIT),
        send(VIA_ALPHA, GUARD_D),
    ];
    let steps = replay::<Subject<GeneratedRecovering>>(&moves);

    assert_eq!(
        replay::<AwaitableSubject<AwaitableGeneratedRecovering>>(&moves),
        steps
    );
    assert_eq!(
        steps[2].result,
        Err(Failure::Execution {
            error: Call::exit("Side"),
            recovered: true,
        })
    );
    // The entry point goes to the history of `Region`. Its slot is empty, so
    // the initial transition of `Region` runs.
    assert_eq!(
        steps[3].trace,
        [
            Call::event("Idle"),
            Call::exit("Idle"),
            Call::effect("Taken"),
            Call::entry("Group"),
            Call::entry("Alpha"),
            Call::effect("Entered"),
            Call::entry("Region"),
            Call::effect("RegionInitial"),
            Call::entry("Leaf").with_data(3),
        ]
    );
}

#[test]
fn a_record_stays_if_the_exit_behavior_of_its_submachine_state_fails() {
    // The failing step records nothing, so the deep history reads the record
    // that the first exit of `Depot` made.
    let moves = [
        send(GO_EPSILON, 0),
        send(HOME, 0),
        send(GO_EPSILON, 0),
        send(G_STEP, 0),
        send(HOME, FAIL_SUBMACHINE_EXIT),
        send(REOPEN, 0),
    ];
    let steps = replay::<Subject<GeneratedRecovering>>(&moves);

    assert_eq!(
        replay::<AwaitableSubject<AwaitableGeneratedRecovering>>(&moves),
        steps
    );
    assert_eq!(
        steps[4].result,
        Err(Failure::Execution {
            error: Call::exit("Epsilon"),
            recovered: true,
        })
    );
    // The child exited before the failure, so the deep history enters it at
    // its record.
    assert_eq!(
        steps[5].trace,
        reopened(&[
            Call::entry("Epsilon"),
            Call::entry("Region"),
            Call::entry("Side"),
        ])
    );
}

#[test]
fn a_deep_history_restores_the_child_at_the_leaf_that_it_left_for_an_exit_point() {
    let steps = steps(&[
        send(GO_EPSILON, 0),
        send(G_STEP, 0),
        send(G_STEP, GUARD_B),
        send(G_QUIT, 0),
        send(REOPEN, 0),
    ]);

    assert!(
        contains_run(
            &steps[3].trace,
            &[Call::effect("Quit"), Call::exit("Epsilon")]
        ),
        "{:?}",
        steps[3]
    );
    // The exit of the child keeps the data of the leaf, so the data does not
    // drop.
    assert!(!steps[3].trace.contains(&Call::dropped("Leaf", GUARD_B)));
    assert!(restores_leaf(&steps[4].trace, GUARD_B), "{:?}", steps[4]);
}

#[test]
fn a_continuation_to_the_deep_history_restores_the_leaf_that_the_child_left_in_the_same_step() {
    let steps = steps(&[send(GO_EPSILON, 0), send(G_STEP, 0), send(G_QUIT, 0)]);

    assert!(
        contains_run(
            &steps[2].trace,
            &[
                Call::effect("Continued"),
                Call::entry("Epsilon"),
                Call::entry("Region"),
                Call::entry("Side"),
            ]
        ),
        "{:?}",
        steps[2]
    );
}

#[test]
fn a_deep_history_restores_the_leaf_of_an_exit_that_a_choice_picked() {
    let steps = steps(&[
        send(GO_EPSILON, 0),
        send(G_STEP, 0),
        send(G_STEP, GUARD_B),
        send(G_PICK, GUARD_C),
        send(REOPEN, 0),
    ]);

    assert!(steps[3].trace.contains(&Call::choice("Pick")));
    assert!(!steps[3].trace.contains(&Call::dropped("Leaf", GUARD_B)));
    assert!(restores_leaf(&steps[4].trace, GUARD_B), "{:?}", steps[4]);
}

#[test]
fn a_deep_history_restores_the_leaf_of_an_exit_that_a_completion_transition_picked() {
    let steps = steps(&[
        send(GO_ZETA, 0),
        send(N_STEP, 0),
        send(M_NEXT, GUARD_A | GUARD_D),
        send(REOPEN, 0),
    ]);

    assert!(
        contains_run(
            &steps[2].trace,
            &[
                Call::completion("Byte"),
                Call::exit("Byte"),
                Call::effect("Bailed"),
            ]
        ),
        "{:?}",
        steps[2]
    );
    assert!(
        restores_a_later_leaf_of_the_mini(&steps[3].trace),
        "{:?}",
        steps[3]
    );
}

#[test]
fn a_deep_history_restores_the_leaf_that_a_child_left_while_its_parent_entered_it() {
    let steps = steps(&[
        send(GO_ZETA, 0),
        send(N_STEP, GUARD_A | GUARD_B),
        send(REOPEN, 0),
    ]);

    assert!(leaves_by_default_entry(&steps[1].trace), "{:?}", steps[1]);
    // A restore runs no effect of the initial transition of the `Mini`.
    assert!(
        contains_run(
            &steps[2].trace,
            &[Call::entry("Zeta"), Call::entry("Bay"), Call::entry("Bit")]
        ),
        "{:?}",
        steps[2]
    );
}

#[test]
fn a_history_restores_the_leaf_that_left_for_an_exit_point_in_an_initial_transition() {
    let steps = steps(&[
        send(GO_ALPHA, 0),
        send(G_STEP, 0),
        send(G_STEP, GUARD_B),
        send(G_CHUTE, GUARD_A),
        send(VIA_ALPHA, GUARD_D),
    ]);

    assert!(
        leaves_through_chute(&steps[3].trace, "Alpha"),
        "{:?}",
        steps[3]
    );
    // `Chute` is in `Region`, so the transition exits `Region` only at the exit
    // point, when the leaf is gone. The history of `Region` holds the leaf
    // nevertheless, and the entry point `Recall` runs no initial transition of
    // `Region`.
    assert!(
        contains_run(
            &steps[4].trace,
            &[
                Call::effect("Entered"),
                Call::entry("Region"),
                Call::entry("Leaf").with_data(GUARD_B),
            ]
        ),
        "{:?}",
        steps[4]
    );
}

#[test]
fn a_history_target_enters_the_restored_leaf_again_after_a_failure_abandons_its_composite_state() {
    let moves = [
        send(CLUSTER, 0),
        send(HOME, 0),
        send(RECALL, 0),
        send(GO_ALPHA, FAIL_EXIT | ONLY_SIMPLE),
        send(RECALL, 0),
    ];
    let steps = replay::<Subject<GeneratedRecovering>>(&moves);

    assert_eq!(
        replay::<AwaitableSubject<AwaitableGeneratedRecovering>>(&moves),
        steps
    );
    assert_eq!(
        steps[3].result,
        Err(Failure::Execution {
            error: Call::exit("Held"),
            recovered: true,
        })
    );
    // The restore of the third step entered `Held`, and the failure abandoned
    // `Group` without an exit. The default entry of `Group` runs the effect
    // `GroupInitial`.
    assert_eq!(
        steps[4].trace,
        [
            Call::event("Idle"),
            Call::exit("Idle"),
            Call::effect("Taken"),
            Call::entry("Group"),
            Call::entry("Held"),
        ]
    );
}

// MARK: Exit points during the entry of a child

#[test]
fn the_default_entry_of_a_mini_can_leave_it() {
    let steps = steps(&[send(GO_GAMMA, GUARD_A | GUARD_B)]);

    assert!(leaves_by_default_entry(&steps[0].trace), "{:?}", steps[0]);
}

#[test]
fn an_entry_point_of_a_mini_can_leave_it() {
    let steps = steps(&[send(VIA_GAMMA, GUARD_A | GUARD_D)]);

    assert!(leaves_by_entry_point(&steps[0].trace), "{:?}", steps[0]);
}

#[test]
fn a_deep_history_restore_of_a_mini_can_leave_it() {
    let steps = steps(&[
        send(GO_ZETA, 0),
        send(N_STEP, 0),
        send(M_NEXT, 0),
        send(HOME, 0),
        send(REOPEN, GUARD_A | GUARD_D),
    ]);

    assert!(leaves_by_restore(&steps[4].trace), "{:?}", steps[4]);
}

#[test]
fn a_grandchild_can_leave_while_its_parent_enters_it() {
    let steps = steps(&[send(GO_DELTA, 0), send(N_STEP, GUARD_A | GUARD_B)]);

    assert!(leaves_in_a_nest(&steps[1].trace), "{:?}", steps[1]);
}

#[test]
fn a_continuation_can_enter_the_same_submachine_state_again_and_then_terminate() {
    let steps = steps(&[send(VIA_ALPHA, GUARD_B | GUARD_C | GUARD_D)]);

    // The choice is outside `Group`, so the first continuation exits `Group`.
    // The second one is terminate: `Group` contains `Alpha`, and the machine
    // does not exit it.
    assert_eq!(steps[0].result, Ok(Response::Terminated));
    assert!(leaves_alpha_twice(&steps[0].trace), "{:?}", steps[0]);
}

#[test]
fn a_failure_after_an_entry_that_leaves_is_a_failure_of_the_parent() {
    let moves = [send(GO_GAMMA, GUARD_A | GUARD_B | FAIL_CHOICE)];
    let steps = replay::<Subject<GeneratedRecovering>>(&moves);

    assert_eq!(
        replay::<AwaitableSubject<AwaitableGeneratedRecovering>>(&moves),
        steps
    );
    assert_eq!(
        steps[0].result,
        Err(Failure::Execution {
            error: Call::choice("GammaBye"),
            recovered: true,
        })
    );
    assert!(leaves_by_default_entry(&steps[0].trace), "{:?}", steps[0]);

    // The parents without a recovery function report the same failure.
    let steps = replay::<Subject<Generated>>(&moves);

    assert_eq!(
        replay::<AwaitableSubject<AwaitableGenerated>>(&moves),
        steps
    );
    assert_eq!(
        steps[0].result,
        Err(Failure::Execution {
            error: Call::choice("GammaBye"),
            recovered: false,
        })
    );
}

#[test]
fn a_parent_recovers_if_the_completion_of_a_recovered_child_fails() {
    let moves = [
        send(GO_EPSILON, 0),
        send(G_STOP, FAIL_EXIT | ONLY_COMPOSITE | GUARD_B | GUARD_C),
    ];
    // The exit of `Region` fails in the child, which recovers into `Rest`.
    // `Rest` completes into the final state, so `Epsilon` completes, and the
    // exit of `Depot` fails in the same way.
    let child = [
        Call::event("Leaf").with_data(3),
        Call::event("Region"),
        Call::exit("Leaf").with_data(3),
        Call::dropped("Leaf", 3),
        Call::exit("Region"),
        Call::recovery(),
        Call::effect("Recovered"),
        Call::entry("Rest"),
        Call::completion("Rest"),
        Call::exit("Rest"),
        Call::effect("Completed"),
        Call::completion("Epsilon"),
        Call::exit("Epsilon"),
        Call::exit("Depot"),
    ];
    let steps = replay::<Subject<GeneratedRecovering>>(&moves);

    assert_eq!(
        replay::<AwaitableSubject<AwaitableGeneratedRecovering>>(&moves),
        steps
    );
    assert_eq!(
        steps[1].result,
        Err(Failure::Execution {
            error: Call::exit("Depot"),
            recovered: true,
        })
    );

    let mut recovered = child.to_vec();

    recovered.extend([
        Call::recovery(),
        Call::effect("Recovered"),
        Call::entry("Idle"),
    ]);

    assert_eq!(steps[1].trace, recovered);

    let steps = replay::<Subject<Generated>>(&moves);

    assert_eq!(
        replay::<AwaitableSubject<AwaitableGenerated>>(&moves),
        steps
    );
    assert_eq!(
        steps[1].result,
        Err(Failure::Execution {
            error: Call::exit("Depot"),
            recovered: false,
        })
    );
    assert_eq!(steps[1].trace, child);
}

// MARK: Exit points after the recovery of a child

/// The calls of a step in which the `Gadget` of `Epsilon` recovers into `Rest`,
/// whose completion transition goes to the exit point `Done`, and `Epsilon`
/// exits.
fn leaving_after_recovery(failed: &[Call]) -> Vec<Call> {
    let mut calls = failed.to_vec();

    calls.extend([
        Call::recovery(),
        Call::effect("Recovered"),
        Call::entry("Rest"),
        Call::completion("Rest"),
        Call::exit("Rest"),
        Call::effect("Quit"),
        Call::exit("Epsilon"),
    ]);

    calls
}

/// The calls of the deep history that enters the `Gadget` of `Epsilon` at
/// `Rest`.
fn reopened_at_rest() -> Vec<Call> {
    reopened(&[
        Call::entry("Epsilon"),
        Call::entry("Rest"),
        Call::completion("Rest"),
    ])
}

#[test]
fn a_child_that_recovers_to_an_exit_point_continues_in_its_parent_and_keeps_its_record() {
    let steps = steps(&[
        send(GO_EPSILON, 0),
        send(G_PICK, FAIL_CHOICE),
        send(G_STEP, FAIL_ENTRY | ONLY_COMPOSITE | GUARD_A | GUARD_C),
        send(REOPEN, 0),
    ]);

    // The child first recovers into `Rest` and stays there. It then fails to
    // enter `Region` again. The failure is not a failure of a choice, so the
    // choice `EpsilonDone` of the continuation does not fail.

    assert_eq!(
        steps[2].result,
        Err(Failure::Execution {
            error: Call::entry("Region"),
            recovered: true,
        })
    );

    let mut continued = leaving_after_recovery(&[
        Call::event("Rest"),
        Call::exit("Rest"),
        Call::effect("Taken"),
        Call::entry("Region"),
    ]);

    continued.extend([
        Call::exit("Depot"),
        Call::choice("EpsilonDone"),
        Call::effect("Continued"),
        Call::entry("Idle"),
    ]);

    assert_eq!(steps[2].trace, continued);
    assert_eq!(steps[3].trace, reopened_at_rest());
}

#[test]
fn a_parent_recovers_if_the_continuation_after_the_recovery_of_its_child_fails() {
    let moves = [
        send(GO_EPSILON, 0),
        send(G_STOP, FAIL_EXIT | ONLY_COMPOSITE | GUARD_A | GUARD_C),
        send(REOPEN, 0),
    ];
    // The exit of `Region` fails in the child, and the exit of `Depot` fails in
    // the continuation.
    let mut failed = leaving_after_recovery(&[
        Call::event("Leaf").with_data(3),
        Call::event("Region"),
        Call::exit("Leaf").with_data(3),
        Call::dropped("Leaf", 3),
        Call::exit("Region"),
    ]);

    failed.push(Call::exit("Depot"));

    let steps = replay::<Subject<GeneratedRecovering>>(&moves);

    assert_eq!(
        replay::<AwaitableSubject<AwaitableGeneratedRecovering>>(&moves),
        steps
    );
    assert_eq!(
        steps[1].result,
        Err(Failure::Execution {
            error: Call::exit("Depot"),
            recovered: true,
        })
    );

    let mut recovered = failed.clone();

    recovered.extend([
        Call::recovery(),
        Call::effect("Recovered"),
        Call::entry("Idle"),
    ]);

    assert_eq!(steps[1].trace, recovered);
    assert_eq!(steps[2].trace, reopened_at_rest());

    // A parent without a recovery function is poisoned.
    let steps = replay::<Subject<Generated>>(&moves[..2]);

    assert_eq!(
        replay::<AwaitableSubject<AwaitableGenerated>>(&moves[..2]),
        steps
    );
    assert_eq!(
        steps[1].result,
        Err(Failure::Execution {
            error: Call::exit("Depot"),
            recovered: false,
        })
    );
    assert_eq!(steps[1].trace, failed);
}

/// Returns `true` if the `Mini` of `Bay` and the `Nest` of `Delta` both left
/// through an exit point, up to the choice of the parent that the continuation
/// of `Delta` goes to.
fn leaves_delta_from_a_nest(trace: &[Call]) -> bool {
    contains_run(
        trace,
        &[
            Call::exit("Bay"),
            Call::effect("Continued"),
            Call::exit("Delta"),
            Call::choice("DeltaChain"),
        ],
    )
}

/// Returns `true` if the completion function of `Bite` answered the exit point,
/// with no choice between.
fn leaves_bite_directly(trace: &[Call]) -> bool {
    contains_run(
        trace,
        &[
            Call::completion("Bite"),
            Call::exit("Bite"),
            Call::effect("Quit"),
        ],
    )
}

/// Returns `true` if `trace` enters `Alpha` in `Group` by default, and the entry
/// drops a record of `Leaf` with `value`.
fn enters_alpha_by_default(trace: &[Call], value: u32) -> bool {
    contains_run(
        trace,
        &[
            Call::entry("Group"),
            Call::entry("Alpha"),
            Call::dropped("Leaf", value),
            Call::effect("GadgetStart"),
        ],
    )
}

/// Returns `true` if `trace` restores `Epsilon` with a child that has `Leaf`
/// with `value` as its record.
fn restores_leaf(trace: &[Call], value: u32) -> bool {
    contains_run(
        trace,
        &[
            Call::entry("Epsilon"),
            Call::entry("Region"),
            Call::entry("Leaf").with_data(value),
        ],
    )
}

/// Returns `true` if `trace` enters `Epsilon` and runs the initial transition of
/// its child.
fn enters_epsilon_by_default(trace: &[Call]) -> bool {
    contains_run(
        trace,
        &[
            Call::entry("Epsilon"),
            Call::effect("GadgetStart"),
            Call::entry("Region"),
        ],
    )
}

/// Returns `true` if `Alpha` left during its entry, the choice of the parent
/// entered it again, and it left during this entry too.
fn leaves_alpha_twice(trace: &[Call]) -> bool {
    contains_run(
        trace,
        &[
            Call::effect("Quit"),
            Call::exit("Alpha"),
            Call::exit("Group"),
            Call::choice("AlphaDone"),
            Call::effect("Continued"),
            Call::entry("Group"),
            Call::entry("Alpha"),
            Call::effect("Bailed"),
            Call::exit("Alpha"),
        ],
    )
}

/// The leaves of a `Mini` that have a completion function.
const LEAVES: [&str; 3] = ["Bit", "Byte", "Bite"];

/// Returns `true` if a `Mini` left during its initial transition.
fn leaves_by_default_entry(trace: &[Call]) -> bool {
    contains_run(
        trace,
        &[
            Call::effect("MiniStart"),
            Call::entry("Bit"),
            Call::completion("Bit"),
            Call::exit("Bit"),
        ],
    )
}

/// Returns `true` if a `Mini` left during the transition of an entry point.
fn leaves_by_entry_point(trace: &[Call]) -> bool {
    contains_run(
        trace,
        &[
            Call::effect("Entered"),
            Call::entry("Byte"),
            Call::completion("Byte"),
            Call::exit("Byte"),
        ],
    )
}

/// Returns `true` if a `Mini` left during a restore. A restore runs no effect
/// between the entry of `Bay` and the entry of the leaf.
fn leaves_by_restore(trace: &[Call]) -> bool {
    LEAVES.into_iter().any(|leaf| {
        contains_run(
            trace,
            &[
                Call::entry("Bay"),
                Call::entry(leaf),
                Call::completion(leaf),
                Call::exit(leaf),
            ],
        )
    })
}

/// Returns `true` if the `Mini` of `Bay` left in the step that entered `Bay`,
/// so that `Bay` exited in the same step.
fn leaves_in_a_nest(trace: &[Call]) -> bool {
    let Some(entered) = position(trace, Call::entry("Bay")) else {
        return false;
    };

    LEAVES.into_iter().any(|leaf| {
        position(trace, Call::completion(leaf)).is_some_and(|completed| {
            entered < completed
                && position(trace, Call::exit("Bay")).is_some_and(|exited| completed < exited)
        })
    })
}

// MARK: Generated sequences

/// The number of random sequences of the corpus. The runner is deterministic,
/// so the corpus is the same in each run.
const SEQUENCES: usize = 24000;

/// How often each exit case occurred in a corpus.
#[derive(Default, Debug)]
struct Reached {
    nested_choice_exit: usize,
    terminate_continuation: usize,
    terminate_after_choice: usize,
    exit_point_of_parent: usize,
    completion_exit_nested: usize,
    completion_exit_direct: usize,
    history_restored: usize,
    restored_leaf: usize,
    restored_nested: usize,
    restored_final: usize,
    left_by_default_entry: usize,
    left_by_entry_point: usize,
    left_by_restore: usize,
    left_in_a_nest: usize,
    left_twice_and_terminated: usize,
    failed_after_leaving: usize,
    restored_after_direct_exit: usize,
    restored_after_choice_exit: usize,
    restored_after_completion_exit: usize,
    recalled_after_chute: usize,
    failed_after_child_recovery: usize,
    continued_after_recovery: usize,
    failed_after_recovery_exit: usize,
}

/// How the children of `Depot` last left their submachine states, as far as a
/// sequence shows it.
#[derive(Default)]
struct Departures {
    /// How the `Gadget` of `Epsilon` left through an exit point, or `None` if
    /// its parent exited it.
    gadget: Option<Departure>,

    /// Set if a completion transition of the `Mini` in the `Nest` of `Zeta`
    /// left through an exit point from a leaf that is not its initial leaf.
    mini_completed: bool,

    /// Set if the `Gadget` of `Alpha` left through the exit point that the
    /// initial transition of `Chute` goes to, and no step has entered or exited
    /// a `Region` since. The history of `Region` then holds the record of this
    /// transition.
    chute: bool,
}

/// The transition of a child that went to an exit point.
#[derive(Copy, Clone)]
enum Departure {
    Direct,
    Choice,
}

impl Departures {
    /// Counts in `reached` the restores in `trace` of a child that left through
    /// an exit point, and notes how the children left in `trace`.
    fn count(&mut self, reached: &mut Reached, trace: &[Call]) {
        // A step can leave `Epsilon` and then restore it, so the note comes
        // before the count.
        if trace.contains(&Call::exit("Epsilon")) {
            let picked = trace.contains(&Call::effect("Picked"));
            let direct =
                trace.contains(&Call::effect("Quit")) || trace.contains(&Call::effect("Bailed"));

            self.gadget = match (picked, direct) {
                (true, _) => Some(Departure::Choice),
                (false, true) => Some(Departure::Direct),
                (false, false) => None,
            };
        }

        if self.chute && recalls_a_leaf_of_alpha(trace) {
            reached.recalled_after_chute += 1;
        }

        if leaves_through_chute(trace, "Alpha") {
            self.chute = true;
        } else if trace.contains(&Call::entry("Region")) || trace.contains(&Call::exit("Region")) {
            self.chute = false;
        }

        if restores_a_leaf(trace) {
            match self.gadget {
                Some(Departure::Direct) => reached.restored_after_direct_exit += 1,
                Some(Departure::Choice) => reached.restored_after_choice_exit += 1,
                None => {}
            }
        }

        // A step can restore `Zeta` and then leave it, so the count comes
        // before the note.
        if self.mini_completed && restores_a_later_leaf_of_the_mini(trace) {
            reached.restored_after_completion_exit += 1;
        }

        if trace.contains(&Call::exit("Zeta")) {
            self.mini_completed = ["Byte", "Bite"].into_iter().any(|leaf| {
                position(trace, Call::completion(leaf)).is_some_and(|completed| {
                    position(trace, Call::exit("Bay")).is_some_and(|exited| completed < exited)
                })
            });
        }
    }
}

/// Returns `true` if the `Gadget` of the submachine state `state` went from
/// `Leaf` to `Chute` in `trace`. A direct exit runs no effect before the exit of `Region`, and a
/// choice runs between the effect and this exit.
fn leaves_through_chute(trace: &[Call], state: &'static str) -> bool {
    contains_run(
        trace,
        &[
            Call::effect("Taken"),
            Call::exit("Region"),
            Call::effect("Quit"),
            Call::exit(state),
        ],
    )
}

/// Returns `true` if `trace` enters `Alpha` and then restores the history of its
/// `Region`. A restore runs no initial transition of `Region`. The data 7 is
/// left out, because the entry point `Inside` enters `Leaf` with it.
fn recalls_a_leaf_of_alpha(trace: &[Call]) -> bool {
    trace.contains(&Call::entry("Alpha"))
        && trace.windows(3).any(|window| {
            window[0] == Call::effect("Entered")
                && window[1] == Call::entry("Region")
                && window[2].name == "Leaf"
                && window[2].data != Some(7)
        })
}

/// Returns `true` if `trace` restores a `Nest` and then its `Mini` at a leaf
/// that the initial transition of the `Mini` does not enter.
fn restores_a_later_leaf_of_the_mini(trace: &[Call]) -> bool {
    ["Byte", "Bite"].into_iter().any(|leaf| {
        contains_run(
            trace,
            &[Call::entry("Zeta"), Call::entry("Bay"), Call::entry(leaf)],
        )
    })
}

/// Returns `true` if `trace` restores a child of `Epsilon` at a leaf that its
/// default entry does not give. The default entry runs the effect
/// `GadgetStart` between `Epsilon` and `Region`, so each of these runs shows a
/// restore.
fn restores_a_leaf(trace: &[Call]) -> bool {
    let epsilon = Call::entry("Epsilon");
    let region = Call::entry("Region");

    contains_run(trace, &[epsilon, region, Call::entry("Side")])
        || contains_run(trace, &[epsilon, Call::entry("Rest")])
        || trace.windows(3).any(|window| {
            window[0] == epsilon
                && window[1] == region
                && window[2].name == "Leaf"
                && window[2].data != Some(3)
        })
}

/// Returns `true` if `trace` restores a `Nest` and then its `Mini` at a leaf.
fn restores_nested(trace: &[Call]) -> bool {
    ["Bit", "Byte", "Bite"].into_iter().any(|leaf| {
        contains_run(
            trace,
            &[Call::entry("Zeta"), Call::entry("Bay"), Call::entry(leaf)],
        )
    })
}

/// Returns `true` if `trace` restores a child whose record is a final state
/// below the top region, or a grandchild whose record is a final state.
fn restores_a_final_record(trace: &[Call]) -> bool {
    contains_run(
        trace,
        &[
            Call::entry("Epsilon"),
            Call::entry("Region"),
            Call::effect("RegionInitial"),
        ],
    ) || contains_run(
        trace,
        &[
            Call::entry("Zeta"),
            Call::entry("Bay"),
            Call::effect("MiniStart"),
        ],
    )
}

/// Returns the position of `call` in `trace`.
fn position(trace: &[Call], call: Call) -> Option<usize> {
    trace.iter().position(|candidate| *candidate == call)
}

/// Returns `true` if the `Gadget` of `Epsilon` recovered in `step`, and the
/// completion transition of `Epsilon` then failed. The step reports a call of
/// this transition that comes after the completion function.
fn fails_in_the_completion_of_a_recovered_child(step: &Step<Response, Failure>) -> bool {
    let Err(Failure::Execution { error, .. }) = &step.result else {
        return false;
    };
    let calls = [
        Call::exit("Epsilon"),
        Call::exit("Depot"),
        Call::effect("Completed"),
        Call::entry("Idle"),
    ];
    let Some(completed) = position(&step.trace, Call::completion("Epsilon")) else {
        return false;
    };

    position(&step.trace, Call::recovery()).is_some_and(|recovered| recovered < completed)
        && calls.contains(error)
        && step.trace[completed..].contains(error)
}

/// Returns `true` if a `Gadget` recovered in `step` and then left through the
/// exit point that its `Rest` answers, and the continuation of its parent
/// succeeded. The parent has no recovery function, so the step reports a
/// recovery only if the root is active.
fn continues_after_recovery(step: &Step<Response, Failure>) -> bool {
    leaves_after_recovery(&step.trace)
        && matches!(
            step.result,
            Err(Failure::Execution {
                recovered: true,
                ..
            })
        )
}

/// Returns `true` if a `Gadget` recovered in `step` and then left through the
/// exit point that its `Rest` answers, and a behavior after this exit failed.
fn fails_after_recovery_exit(step: &Step<Response, Failure>) -> bool {
    let Err(Failure::Execution { error, .. }) = &step.result else {
        return false;
    };
    let Some(left) = position(&step.trace, Call::effect("Quit")) else {
        return false;
    };

    leaves_after_recovery(&step.trace) && step.trace[left + 1..].contains(error)
}

/// Returns `true` if `trace` has a recovery, and after it the completion
/// transition of `Rest` to the exit point.
fn leaves_after_recovery(trace: &[Call]) -> bool {
    position(trace, Call::recovery()).is_some_and(|recovered| {
        contains_run(
            &trace[recovered..],
            &[
                Call::completion("Rest"),
                Call::exit("Rest"),
                Call::effect("Quit"),
            ],
        )
    })
}

/// Returns `true` if `trace` has `calls` in a row.
fn contains_run(trace: &[Call], calls: &[Call]) -> bool {
    trace.windows(calls.len()).any(|window| window == calls)
}

/// Returns `true` if the step left `Group` with `Alpha` through the
/// continuation of `Alpha`, so that `Group` recorded `Alpha`.
fn leaves_group_through_alpha(trace: &[Call]) -> bool {
    let Some(group) = position(trace, Call::exit("Group")) else {
        return false;
    };
    let Some(alpha) = position(trace, Call::exit("Alpha")) else {
        return false;
    };

    [Call::choice("AlphaDone"), Call::choice("AlphaPicked")]
        .into_iter()
        .filter_map(|choice| position(trace, choice))
        .any(|choice| alpha < group && group < choice)
}

/// Returns `true` if the choice of the parent in `trace` returned the history
/// of `Group` for `event`.
///
/// The other targets of these choices are `Held`, `Idle` and `Alpha`. A direct
/// entry of `Alpha` can give the same trace as a history restore, because
/// `Group` records `Alpha` when it exits. The function reads the branch that
/// applies to `event` in the description, so that only a step that selected a
/// history target counts.
fn targets_history(description: &Description, trace: &[Call], event: Event) -> bool {
    ["AlphaDone", "AlphaPicked"]
        .into_iter()
        .filter(|name| trace.contains(&Call::choice(name)))
        .filter_map(|name| {
            description
                .vertex(name)
                .branches
                .iter()
                .find(|branch| branch.applies(&event, 0))
        })
        .any(|branch| branch.target.destination == Destination::History("Group"))
}

impl Reached {
    /// Counts the cases that the sequence `moves` reaches, from `expected`.
    fn count(&mut self, mut expected: Expected, moves: &[Move]) {
        let description = description(false);
        let mut departures = Departures::default();

        for step in moves {
            expected = Reference::<Generated>::apply(expected, step);

            let (Move::Send(input), Last::Handled(handled)) = (step, &expected.last) else {
                continue;
            };

            let trace = &handled.trace;

            if handled.result.is_err() {
                if leaves_by_default_entry(trace)
                    || leaves_by_entry_point(trace)
                    || leaves_by_restore(trace)
                {
                    self.failed_after_leaving += 1;
                }

                if fails_in_the_completion_of_a_recovered_child(handled) {
                    self.failed_after_child_recovery += 1;
                }

                if fails_after_recovery_exit(handled) {
                    self.failed_after_recovery_exit += 1;
                }

                // A failed step can drop a record.
                departures = Departures::default();

                if continues_after_recovery(handled) {
                    self.continued_after_recovery += 1;
                }

                continue;
            }

            departures.count(self, trace);

            let terminated = handled.result == Ok(Response::Terminated);
            let left = trace.contains(&Call::exit("Alpha"));

            if trace.contains(&Call::choice("Select")) && trace.contains(&Call::exit("Delta")) {
                self.nested_choice_exit += 1;
            }

            if terminated && left {
                self.terminate_continuation += 1;
            }

            if terminated && left && trace.contains(&Call::choice("Pick")) {
                self.terminate_after_choice += 1;
            }

            if contains_run(
                trace,
                &[
                    Call::exit("Bay"),
                    Call::effect("Continued"),
                    Call::exit("Delta"),
                ],
            ) {
                self.exit_point_of_parent += 1;
            }

            if let Some(completion) = position(trace, Call::completion("Bite")) {
                let after = |call: Call| position(trace, call).is_some_and(|at| completion < at);

                if after(Call::exit("Bay")) && after(Call::exit("Delta")) {
                    self.completion_exit_nested += 1;
                }

                if after(Call::exit("Gamma")) {
                    self.completion_exit_direct += 1;
                }
            }

            if leaves_group_through_alpha(trace)
                && targets_history(&description, trace, (*input).into())
                && contains_run(trace, &[Call::entry("Group"), Call::entry("Alpha")])
                && !trace.contains(&Call::effect("GroupInitial"))
            {
                self.history_restored += 1;
            }

            if restores_a_leaf(trace) {
                self.restored_leaf += 1;
            }

            if restores_nested(trace) {
                self.restored_nested += 1;
            }

            if restores_a_final_record(trace) {
                self.restored_final += 1;
            }

            if leaves_by_default_entry(trace) {
                self.left_by_default_entry += 1;
            }

            if leaves_by_entry_point(trace) {
                self.left_by_entry_point += 1;
            }

            if leaves_by_restore(trace) {
                self.left_by_restore += 1;
            }

            if leaves_in_a_nest(trace) {
                self.left_in_a_nest += 1;
            }

            if terminated && leaves_alpha_twice(trace) {
                self.left_twice_and_terminated += 1;
            }
        }
    }
}

#[test]
fn the_random_sequences_of_the_property_tests_reach_each_exit_case() {
    let strategy = Reference::<Generated>::sequential_strategy(1..40);
    let mut runner = TestRunner::deterministic();
    let mut reached = Reached::default();

    for _ in 0..SEQUENCES {
        let Ok(tree) = strategy.new_tree(&mut runner) else {
            panic!("the strategy has no value");
        };
        let (expected, moves, _) = tree.current();

        reached.count(expected, &moves);
    }

    assert!(reached.nested_choice_exit >= 5, "{reached:?}");
    assert!(reached.terminate_continuation >= 5, "{reached:?}");
    assert!(reached.terminate_after_choice >= 5, "{reached:?}");
    assert!(reached.exit_point_of_parent >= 5, "{reached:?}");
    assert!(reached.completion_exit_nested >= 5, "{reached:?}");
    assert!(reached.completion_exit_direct >= 5, "{reached:?}");
    assert!(reached.history_restored >= 5, "{reached:?}");
    assert!(reached.restored_leaf >= 5, "{reached:?}");
    assert!(reached.restored_nested >= 5, "{reached:?}");
    assert!(reached.restored_final >= 5, "{reached:?}");
    assert!(reached.left_by_default_entry >= 5, "{reached:?}");
    assert!(reached.left_by_entry_point >= 5, "{reached:?}");
    assert!(reached.left_by_restore >= 5, "{reached:?}");
    assert!(reached.left_in_a_nest >= 5, "{reached:?}");
    assert!(reached.left_twice_and_terminated >= 5, "{reached:?}");
    assert!(reached.failed_after_leaving >= 5, "{reached:?}");
    assert!(reached.restored_after_direct_exit >= 5, "{reached:?}");
    assert!(reached.restored_after_choice_exit >= 5, "{reached:?}");
    // This case is rare, because it needs a completion transition of the
    // `Mini` under two guard bits and then a restore of the `Nest`.
    assert!(reached.restored_after_completion_exit >= 1, "{reached:?}");
    // This case is rare too, because no step between the exit and the entry
    // point of `Alpha` can enter or exit a `Region`.
    assert!(reached.recalled_after_chute >= 1, "{reached:?}");
    // This case is rare too, because one step must fail in the `Gadget` of
    // `Epsilon` and again in the completion transition of `Epsilon`.
    assert!(reached.failed_after_child_recovery >= 1, "{reached:?}");
    assert!(reached.continued_after_recovery >= 5, "{reached:?}");
    assert!(reached.failed_after_recovery_exit >= 5, "{reached:?}");
}
