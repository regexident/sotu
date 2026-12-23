//! Tests that show that the property tests of the `composition` fixture reach
//! the exit cases.
//!
//! A property test that passes does not show that a case occurred. The tests in
//! this module give the evidence in two ways. A fixed sequence of events takes
//! each case in turn, and the model and each parent must agree on its complete
//! trace. A deterministic corpus of the random sequences that the property tests
//! draw must contain each case a number of times.

use proptest::strategy::{Strategy, ValueTree};
use proptest::test_runner::TestRunner;
use proptest_state_machine::{ReferenceStateMachine, StateMachineTest};

use super::description::description;
use super::{
    AwaitableGenerated, AwaitableGeneratedRecovering, G_BAIL, G_PICK, G_QUIT, GO_ALPHA, GO_DELTA,
    Generated, GeneratedRecovering, M_PICK, M_RELAY, N_STEP, RECALL,
};
use crate::awaitable::AwaitableSubject;
use crate::drive::Drive;
use crate::harness::{GUARD_A, GUARD_B, GUARD_C, GUARD_D, Input};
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

/// The calls of the step that enters `Alpha` from `Idle` and that a history
/// target of `Group` repeats: the submachine state is entered by default.
fn alpha_by_default() -> Vec<Call> {
    vec![
        Call::event("Idle"),
        Call::exit("Idle"),
        Call::effect("Taken"),
        Call::entry("Group"),
        Call::entry("Alpha"),
        Call::effect("GadgetStart"),
        Call::entry("Region"),
        Call::effect("RegionInitial"),
        Call::entry("Leaf").with_data(3),
    ]
}

#[test]
fn a_choice_of_a_grandchild_that_picks_the_exit_point_runs_the_exits_of_both_submachine_states() {
    let steps = steps(&[send(GO_DELTA, 0), send(N_STEP, 0), send(M_PICK, GUARD_C)]);

    assert_eq!(steps[2].result, Ok(Response::Transitioned));
    // The choice of the `Mini` picks the exit point. The `Mini` finishes its
    // transition, `Bay` exits, and the continuation of `Bay` maps the exit point
    // to the exit point of the `Nest`. The `Nest` finishes its transition,
    // `Delta` exits, and the choice of the parent decides last.
    assert_eq!(
        steps[2].trace,
        [
            Call::event("Bit"),
            Call::exit("Bit"),
            Call::effect("Taken"),
            Call::choice("Select"),
            Call::effect("Picked"),
            Call::exit("Bay"),
            Call::effect("Continued"),
            Call::exit("Delta"),
            Call::choice("DeltaChain"),
            Call::effect("Continued"),
            Call::entry("Group"),
            Call::effect("GroupInitial"),
            Call::entry("Held"),
        ]
    );
}

#[test]
fn a_choice_of_a_grandchild_that_picks_the_exit_point_can_end_in_a_terminate_target() {
    let steps = steps(&[
        send(GO_DELTA, 0),
        send(N_STEP, 0),
        send(M_PICK, GUARD_C | GUARD_D),
    ]);

    assert_eq!(steps[2].result, Ok(Response::Terminated));
    // The choice of the parent returns terminate. Both submachine states exited
    // before, and no composite state exits.
    assert_eq!(
        steps[2].trace,
        [
            Call::event("Bit"),
            Call::exit("Bit"),
            Call::effect("Taken"),
            Call::choice("Select"),
            Call::effect("Picked"),
            Call::exit("Bay"),
            Call::effect("Continued"),
            Call::exit("Delta"),
            Call::choice("DeltaChain"),
            Call::effect("Continued"),
        ]
    );
}

#[test]
fn a_completion_function_of_a_grandchild_that_answers_the_exit_point_runs_the_exits_of_both_submachine_states()
 {
    let steps = steps(&[send(GO_DELTA, 0), send(N_STEP, 0), send(M_RELAY, GUARD_B)]);

    assert_eq!(steps[2].result, Ok(Response::Transitioned));
    // The `Mini` moves to `Bite`, and the completion function of `Bite` answers
    // the exit point in the same step. The `Mini` finishes its transition,
    // `Bay` exits, and the continuation of `Bay` maps the exit point to the exit
    // point of the `Nest`. The `Nest` finishes its transition, `Delta` exits,
    // and the choice of the parent decides last.
    assert_eq!(
        steps[2].trace,
        [
            Call::event("Bit"),
            Call::exit("Bit"),
            Call::effect("Taken"),
            Call::entry("Bite"),
            Call::completion("Bite"),
            Call::exit("Bite"),
            Call::effect("Quit"),
            Call::exit("Bay"),
            Call::effect("Continued"),
            Call::exit("Delta"),
            Call::choice("DeltaChain"),
            Call::effect("Continued"),
            Call::entry("Group"),
            Call::effect("GroupInitial"),
            Call::entry("Held"),
        ]
    );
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
    // The completion transition of `Bite` goes to the choice of the `Mini`, and
    // the choice picks the exit point. Both submachine states exit after that.
    assert_eq!(
        steps[2].trace,
        [
            Call::event("Bit"),
            Call::exit("Bit"),
            Call::effect("Taken"),
            Call::entry("Bite"),
            Call::completion("Bite"),
            Call::exit("Bite"),
            Call::effect("Taken"),
            Call::choice("Select"),
            Call::effect("Picked"),
            Call::exit("Bay"),
            Call::effect("Continued"),
            Call::exit("Delta"),
            Call::choice("DeltaChain"),
            Call::effect("Continued"),
            Call::entry("Group"),
            Call::effect("GroupInitial"),
            Call::entry("Held"),
        ]
    );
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
    // The choice of the parent returns terminate. Both submachine states exited
    // before, and no composite state exits.
    assert_eq!(
        steps[2].trace,
        [
            Call::event("Bit"),
            Call::exit("Bit"),
            Call::effect("Taken"),
            Call::entry("Bite"),
            Call::completion("Bite"),
            Call::exit("Bite"),
            Call::effect("Quit"),
            Call::exit("Bay"),
            Call::effect("Continued"),
            Call::exit("Delta"),
            Call::choice("DeltaChain"),
            Call::effect("Continued"),
        ]
    );
}

#[test]
fn a_continuation_that_maps_to_terminate_exits_the_child_and_the_submachine_state_only() {
    let steps = steps(&[send(GO_ALPHA, 0), send(G_BAIL, 0)]);

    assert_eq!(steps[1].result, Ok(Response::Terminated));
    assert_eq!(
        steps[1].trace,
        [
            Call::event("Leaf").with_data(3),
            Call::event("Region"),
            Call::exit("Leaf").with_data(3),
            Call::dropped("Leaf", 3),
            Call::exit("Region"),
            Call::effect("Bailed"),
            Call::exit("Alpha"),
            Call::effect("Continued"),
        ]
    );
}

#[test]
fn a_continuation_that_maps_to_terminate_after_a_choice_of_the_child_exits_no_composite_state() {
    let steps = steps(&[send(GO_ALPHA, 0), send(G_PICK, GUARD_C | GUARD_D)]);

    assert_eq!(steps[1].result, Ok(Response::Terminated));
    // `Group` contains `Alpha` and does not exit.
    assert_eq!(
        steps[1].trace,
        [
            Call::event("Leaf").with_data(3),
            Call::exit("Leaf").with_data(3),
            Call::dropped("Leaf", 3),
            Call::effect("Taken"),
            Call::choice("Pick"),
            Call::exit("Region"),
            Call::effect("Picked"),
            Call::exit("Alpha"),
            Call::effect("Continued"),
        ]
    );
}

#[test]
fn a_history_target_enters_the_submachine_state_by_default_after_a_direct_exit() {
    let steps = steps(&[send(GO_ALPHA, 0), send(G_QUIT, 0), send(RECALL, 0)]);

    // `Group` leaves with `Alpha` and records it.
    assert_eq!(
        steps[1].trace,
        [
            Call::event("Leaf").with_data(3),
            Call::exit("Leaf").with_data(3),
            Call::dropped("Leaf", 3),
            Call::exit("Region"),
            Call::effect("Quit"),
            Call::exit("Alpha"),
            Call::exit("Group"),
            Call::choice("AlphaDone"),
            Call::effect("Continued"),
            Call::entry("Idle"),
        ]
    );
    assert_eq!(steps[2].result, Ok(Response::Transitioned));
    assert_eq!(steps[2].trace, alpha_by_default());
}

#[test]
fn a_history_target_enters_the_submachine_state_by_default_after_an_exit_that_a_choice_picked() {
    let steps = steps(&[
        send(GO_ALPHA, 0),
        send(G_PICK, GUARD_C | GUARD_B),
        send(RECALL, 0),
    ]);

    assert_eq!(
        steps[1].trace,
        [
            Call::event("Leaf").with_data(3),
            Call::exit("Leaf").with_data(3),
            Call::dropped("Leaf", 3),
            Call::effect("Taken"),
            Call::choice("Pick"),
            Call::exit("Region"),
            Call::effect("Picked"),
            Call::exit("Alpha"),
            Call::exit("Group"),
            Call::choice("AlphaPicked"),
            Call::effect("Continued"),
            Call::entry("Idle"),
        ]
    );
    assert_eq!(steps[2].result, Ok(Response::Transitioned));
    assert_eq!(steps[2].trace, alpha_by_default());
}

#[test]
fn a_history_target_after_a_direct_exit_enters_the_submachine_state_by_default_in_the_same_step() {
    let steps = steps(&[send(GO_ALPHA, 0), send(G_QUIT, GUARD_C)]);

    assert_eq!(steps[1].result, Ok(Response::Transitioned));
    // The first segment of the transition leaves `Group` with `Alpha` and
    // records it. The choice of the parent then targets the history of `Group`.
    assert_eq!(
        steps[1].trace,
        [
            Call::event("Leaf").with_data(3),
            Call::exit("Leaf").with_data(3),
            Call::dropped("Leaf", 3),
            Call::exit("Region"),
            Call::effect("Quit"),
            Call::exit("Alpha"),
            Call::exit("Group"),
            Call::choice("AlphaDone"),
            Call::effect("Continued"),
            Call::entry("Group"),
            Call::entry("Alpha"),
            Call::effect("GadgetStart"),
            Call::entry("Region"),
            Call::effect("RegionInitial"),
            Call::entry("Leaf").with_data(3),
        ]
    );
}

#[test]
fn a_history_target_after_an_exit_that_a_choice_picked_enters_the_submachine_state_by_default() {
    let steps = steps(&[send(GO_ALPHA, 0), send(G_PICK, GUARD_C)]);

    assert_eq!(steps[1].result, Ok(Response::Transitioned));
    assert_eq!(
        steps[1].trace,
        [
            Call::event("Leaf").with_data(3),
            Call::exit("Leaf").with_data(3),
            Call::dropped("Leaf", 3),
            Call::effect("Taken"),
            Call::choice("Pick"),
            Call::exit("Region"),
            Call::effect("Picked"),
            Call::exit("Alpha"),
            Call::exit("Group"),
            Call::choice("AlphaPicked"),
            Call::effect("Continued"),
            Call::entry("Group"),
            Call::entry("Alpha"),
            Call::effect("GadgetStart"),
            Call::entry("Region"),
            Call::effect("RegionInitial"),
            Call::entry("Leaf").with_data(3),
        ]
    );
}

// MARK: Generated sequences

/// The number of random sequences of the corpus. The runner is deterministic,
/// so the corpus is the same in each run.
const SEQUENCES: usize = 4000;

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
}

/// Returns the position of `call` in `trace`.
fn position(trace: &[Call], call: Call) -> Option<usize> {
    trace.iter().position(|candidate| *candidate == call)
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

        for step in moves {
            expected = Reference::<Generated>::apply(expected, step);

            let (Move::Send(input), Last::Handled(handled)) = (step, &expected.last) else {
                continue;
            };

            if handled.result.is_err() {
                continue;
            }

            let trace = &handled.trace;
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
}
