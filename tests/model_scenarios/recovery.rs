//! The recovery function of a machine: the failure of a behavior during a
//! transition, and the transition from the top region to the recovery target.
//!
//! Unless a test says otherwise, the machine starts in `Shallow` and its
//! recovery function names `Beside` with the effect `Start`. The transition
//! from `Shallow` to `Aux` exits two states, runs one effect and enters two
//! states. None of the calls of the recovery target occurs in this transition,
//! so a call that fails in one of them never fails again in the target.

use crate::model::{
    Answer, Call, Event, Failed, Failure, Model, Response, Step, Target, Termination,
};
use crate::rig::{Rig, active, completion, effect, entry, event, exit, to, to_outer, to_plain};

/// The rig whose initial leaf is `Shallow` and whose recovery function names
/// `Beside` with the effect `Start`, and the event that moves `Shallow` to
/// `Aux` with the effect `Taken`.
fn recovering() -> (Rig, Event) {
    let mut rig = Rig::new(Target::vertex("Shallow"))
        .recovering(Target::vertex("Beside").with_effect("Start"));
    let answers = rig.event(&[("Shallow", to("Aux"))]);

    (rig, answers)
}

/// The calls of the transition into the recovery target `Beside`.
fn beside_entry_trace() -> Vec<Call> {
    vec![
        Call::recovery(),
        effect("Start"),
        entry("Outer"),
        entry("Inner"),
        entry("Beside"),
    ]
}

/// Returns the calls up to the failing call `call` of the transition from
/// `Shallow` to `Aux`, followed by `rest`.
fn calls_until(call: Call, rest: Vec<Call>) -> Vec<Call> {
    let transition = [
        event("Shallow"),
        exit("Shallow"),
        exit("Outer"),
        effect("Taken"),
        entry("Side"),
        entry("Aux"),
    ];
    let end = transition
        .iter()
        .position(|candidate| *candidate == call)
        .map_or(transition.len(), |position| position + 1);
    let mut calls = transition[..end].to_vec();

    calls.extend(rest);

    calls
}

/// Runs the transition from `Shallow` to `Aux` in a model that fails on
/// `call`.
fn failing_transition(call: Call) -> (Model, Step<Response, Failure>) {
    let (rig, answers) = recovering();
    let mut model = rig.started_failing_on(call);
    let step = model.handle(answers);

    (model, step)
}

/// Asserts that the transition that failed on `call` ended in the recovery
/// target, after the calls up to `call`.
fn assert_recovered_in_beside(call: Call) {
    let (model, step) = failing_transition(call);

    assert_eq!(
        step.result,
        Err(Failure::Execution {
            error: call,
            recovered: true
        })
    );
    assert_eq!(step.trace, calls_until(call, beside_entry_trace()));
    assert_eq!(
        model.configuration().cloned(),
        active(&["Outer", "Inner", "Beside"])
    );
    assert!(!model.is_poisoned());
    assert_eq!(model.termination(), None);
}

// MARK: Failure at each behavior of a transition

#[test]
fn failing_first_exit_leads_to_the_recovery_target_without_the_second_exit() {
    assert_recovered_in_beside(exit("Shallow"));
}

#[test]
fn failing_second_exit_leads_to_the_recovery_target_without_the_effect() {
    assert_recovered_in_beside(exit("Outer"));
}

#[test]
fn failing_effect_leads_to_the_recovery_target_without_an_entry_of_the_old_target() {
    assert_recovered_in_beside(effect("Taken"));
}

#[test]
fn failing_composite_entry_leads_to_the_recovery_target_without_an_exit_of_the_entered_state() {
    assert_recovered_in_beside(entry("Side"));
}

#[test]
fn failing_leaf_entry_leads_to_the_recovery_target_without_an_exit_of_the_composite_state() {
    assert_recovered_in_beside(entry("Aux"));
}

#[test]
fn recovered_machine_handles_the_next_event_from_the_recovery_target() {
    let (mut rig, moving) = recovering();
    let leaving = rig.event(&[("Beside", to_plain("Idle"))]);
    let mut model = rig.started_failing_on(entry("Aux"));

    assert!(model.handle(moving).result.is_err());

    let step = model.handle(leaving);

    assert_eq!(step.result, Ok(Response::Transitioned));
    // The exits of `Inner` and `Outer` show that the machine entered the
    // composite states of the recovery target. No exit of `Side` shows that
    // the failed transition left no active state behind.
    assert_eq!(
        step.trace,
        [
            event("Beside"),
            exit("Beside"),
            exit("Inner"),
            exit("Outer"),
            entry("Idle"),
        ]
    );
    assert_eq!(model.configuration().cloned(), active(&["Idle"]));
}

// MARK: Failure while entering the recovery target

/// Runs the transition from `Shallow` to `Aux` in a model that fails on
/// `Taken`, and then on `second` in the transition to the recovery target.
fn failing_recovery_target(second: Call) -> (Model, Step<Response, Failure>) {
    let (rig, answers) = recovering();
    let mut model = rig.started_failing_on(effect("Taken"));

    model.arm(second);

    let step = model.handle(answers);

    assert_eq!(
        step.result,
        Err(Failure::Execution {
            error: second,
            recovered: false
        })
    );
    assert_eq!(model.configuration(), None);
    assert!(model.is_poisoned());
    assert_eq!(model.termination(), None);

    (model, step)
}

#[test]
fn failing_entry_of_the_recovery_target_poisons_the_machine_and_reports_its_error() {
    let (_, step) = failing_recovery_target(entry("Beside"));

    assert_eq!(
        step.trace,
        [
            event("Shallow"),
            exit("Shallow"),
            exit("Outer"),
            effect("Taken"),
            Call::recovery(),
            effect("Start"),
            entry("Outer"),
            entry("Inner"),
            entry("Beside"),
        ]
    );
}

#[test]
fn failing_effect_of_the_recovery_target_poisons_the_machine_before_any_entry() {
    let (_, step) = failing_recovery_target(effect("Start"));

    assert_eq!(
        step.trace,
        [
            event("Shallow"),
            exit("Shallow"),
            exit("Outer"),
            effect("Taken"),
            Call::recovery(),
            effect("Start"),
        ]
    );
}

#[test]
fn reset_of_a_poisoned_machine_with_a_recovery_function_runs_only_the_initial_transition() {
    let (mut model, _) = failing_recovery_target(entry("Beside"));

    model.disarm();

    let step = model.reset();

    // The recovery function does not run, because the reset does not fail.
    assert_eq!(step.result, Ok(()));
    assert_eq!(step.trace, [entry("Outer"), entry("Shallow")]);
    assert_eq!(
        model.configuration().cloned(),
        active(&["Outer", "Shallow"])
    );
    assert!(!model.is_poisoned());
}

// MARK: Completion events of the recovery target

/// Returns the rig of [`recovering`] with the completion function of `Beside`
/// that gives `answer`, and the event of the transition to `Aux`.
fn completing(answer: Answer) -> (Rig, Event) {
    let (rig, answers) = recovering();

    (rig.completing("Beside", answer), answers)
}

#[test]
fn recovery_target_raises_its_completion_event_after_its_entry_behavior() {
    let call = effect("Taken");
    let (rig, answers) = completing(Answer::Unhandled);
    let mut model = rig.started_failing_on(call);

    let step = model.handle(answers);

    assert_eq!(
        step.result,
        Err(Failure::Execution {
            error: call,
            recovered: true
        })
    );
    assert_eq!(
        step.trace,
        calls_until(
            call,
            [beside_entry_trace(), vec![completion("Beside")]].concat()
        )
    );
    assert_eq!(
        model.configuration().cloned(),
        active(&["Outer", "Inner", "Beside"])
    );
}

#[test]
fn completion_transition_of_the_recovery_target_runs_before_the_call_returns() {
    let call = effect("Taken");
    let (rig, answers) = completing(to_plain("Idle"));
    let mut model = rig.started_failing_on(call);

    let step = model.handle(answers);

    assert_eq!(
        step.result,
        Err(Failure::Execution {
            error: call,
            recovered: true
        })
    );
    let rest = [
        beside_entry_trace(),
        vec![
            completion("Beside"),
            exit("Beside"),
            exit("Inner"),
            exit("Outer"),
            entry("Idle"),
        ],
    ]
    .concat();
    assert_eq!(step.trace, calls_until(call, rest));
    assert_eq!(model.configuration().cloned(), active(&["Idle"]));
}

#[test]
fn failing_completion_function_of_the_recovery_target_is_reported_in_place_of_the_error() {
    let (rig, answers) = completing(Answer::Unhandled);
    let mut model = rig.started_failing_on(effect("Taken"));

    model.arm(completion("Beside"));

    let step = model.handle(answers);

    assert_eq!(
        step.result,
        Err(Failure::Completion {
            error: completion("Beside")
        })
    );
    assert_eq!(
        step.trace,
        calls_until(
            effect("Taken"),
            [beside_entry_trace(), vec![completion("Beside")]].concat()
        )
    );
    // The recovery target is entered, and the completion event is consumed.
    assert_eq!(
        model.configuration().cloned(),
        active(&["Outer", "Inner", "Beside"])
    );
    assert!(!model.is_poisoned());
}

#[test]
fn init_with_failing_completion_function_of_the_recovery_target_returns_an_active_machine() {
    let (rig, _) = completing(Answer::Unhandled);
    let mut model = rig.model();

    model.arm(entry("Shallow"));
    model.arm(completion("Beside"));

    let step = model.init();

    assert_eq!(
        step.result,
        Err(Failed {
            error: completion("Beside"),
            recovered: true
        })
    );
    assert_eq!(
        step.trace,
        [
            vec![entry("Outer"), entry("Shallow")],
            beside_entry_trace(),
            vec![completion("Beside")],
        ]
        .concat()
    );
    assert_eq!(
        model.configuration().cloned(),
        active(&["Outer", "Inner", "Beside"])
    );
}

// MARK: Recovery targets that end the machine

#[test]
fn recovery_target_terminate_ends_the_machine_without_a_further_call() {
    let call = effect("Taken");
    let mut rig = Rig::new(Target::vertex("Shallow")).recovering(Target::terminate());
    let answers = rig.event(&[("Shallow", to("Aux"))]);
    let mut model = rig.started_failing_on(call);

    let step = model.handle(answers);

    // The machine is not active, so the failure does not report a recovery.
    assert_eq!(
        step.result,
        Err(Failure::Execution {
            error: call,
            recovered: false
        })
    );
    assert_eq!(
        step.trace,
        [
            event("Shallow"),
            exit("Shallow"),
            exit("Outer"),
            call,
            Call::recovery(),
        ]
    );
    assert_eq!(model.termination(), Some(Termination::Terminated));
    assert_eq!(model.configuration(), None);
    assert!(!model.is_poisoned());
}

#[test]
fn recovery_target_exit_point_ends_the_machine_without_an_exit_behavior() {
    let call = entry("Aux");
    let mut rig =
        Rig::new(Target::vertex("Shallow")).recovering(Target::exit("Leave").with_effect("Start"));
    let answers = rig.event(&[("Shallow", to("Aux"))]);
    let mut model = rig.started_failing_on(call);

    let step = model.handle(answers);

    assert_eq!(
        step.result,
        Err(Failure::Execution {
            error: call,
            recovered: false
        })
    );
    // `Side` and `Aux` were entered, and neither one is exited.
    assert_eq!(
        step.trace,
        [
            event("Shallow"),
            exit("Shallow"),
            exit("Outer"),
            effect("Taken"),
            entry("Side"),
            call,
            Call::recovery(),
            effect("Start"),
        ]
    );
    assert_eq!(model.termination(), Some(Termination::Exited("Leave")));
    assert_eq!(model.configuration(), None);
    assert!(!model.is_poisoned());
}

// MARK: Initial transition and reset

/// The rig whose initial target is `Outer` and whose recovery function names
/// `Idle`.
fn starting_in_outer() -> Rig {
    Rig::new(to_outer()).recovering(Target::vertex("Idle"))
}

/// The calls of the initial transition up to the failing entry of `Deep`, the
/// recovery function and the entry of the recovery target.
fn initial_transition_with_recovery() -> Vec<Call> {
    vec![
        effect("Start"),
        entry("Outer"),
        effect("OuterInitial"),
        entry("Inner"),
        effect("InnerInitial"),
        entry("Deep"),
        Call::recovery(),
        entry("Idle"),
    ]
}

#[test]
fn init_with_failing_entry_returns_the_error_and_the_machine_in_the_recovery_target() {
    let mut model = starting_in_outer().model();

    model.arm(entry("Deep"));

    let step = model.init();

    assert_eq!(
        step.result,
        Err(Failed {
            error: entry("Deep"),
            recovered: true
        })
    );
    assert_eq!(step.trace, initial_transition_with_recovery());
    assert_eq!(model.configuration().cloned(), active(&["Idle"]));
    assert!(!model.is_poisoned());
}

#[test]
fn init_with_failing_recovery_target_returns_the_poisoned_machine() {
    let mut model = starting_in_outer().model();

    model.arm(entry("Deep"));
    model.arm(entry("Idle"));

    let step = model.init();

    assert_eq!(
        step.result,
        Err(Failed {
            error: entry("Idle"),
            recovered: false
        })
    );
    assert_eq!(step.trace, initial_transition_with_recovery());
    assert_eq!(model.configuration(), None);
    assert!(model.is_poisoned());
}

#[test]
fn reset_with_failing_entry_applies_the_recovery_function_in_the_same_way() {
    let mut model = starting_in_outer().started();

    assert_eq!(
        model.configuration().cloned(),
        active(&["Outer", "Inner", "Deep"])
    );

    model.arm(entry("Deep"));

    let step = model.reset();

    assert_eq!(
        step.result,
        Err(Failed {
            error: entry("Deep"),
            recovered: true
        })
    );
    // `Deep`, `Inner` and `Outer` were active, and none of them is exited.
    assert_eq!(step.trace, initial_transition_with_recovery());
    assert_eq!(model.configuration().cloned(), active(&["Idle"]));
    assert!(!model.is_poisoned());
}

// MARK: Failures that do not recover

#[test]
fn failing_handler_does_not_call_the_recovery_function() {
    let call = event("Shallow");
    let (rig, answers) = recovering();
    let mut model = rig.started_failing_on(call);

    let step = model.handle(answers);

    assert_eq!(
        step.result,
        Err(Failure::Selection {
            error: call,
            event: answers
        })
    );
    assert_eq!(step.trace, [call]);
    assert_eq!(
        model.configuration().cloned(),
        active(&["Outer", "Shallow"])
    );
}
