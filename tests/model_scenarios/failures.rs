//! The failure of a function during a step, and a machine that has no
//! configuration.

use crate::model::{
    Answer, Call, Event, Failed, Failure, Model, Rejection, Response, Step, Target,
};
use crate::rig::{
    Rig, active, completion, effect, entry, event, exit, to, to_deep, to_outer, to_plain,
};

// MARK: Failure during selection

#[test]
fn failing_handler_of_the_leaf_returns_the_event_and_keeps_the_configuration() {
    let mut rig = Rig::new(to_deep());
    let handled_by_outer = rig.event(&[("Outer", Answer::Handled)]);
    let to_beside = rig.event(&[("Deep", to_plain("Beside"))]);
    let mut model = rig.started_failing_on(event("Deep"));

    let step = model.handle(handled_by_outer);

    assert_eq!(
        step.result,
        Err(Failure::Selection {
            error: event("Deep"),
            event: handled_by_outer
        })
    );
    // No containing handler is called.
    assert_eq!(step.trace, [event("Deep")]);
    assert_eq!(
        model.configuration().cloned(),
        active(&["Outer", "Inner", "Deep"])
    );
    assert!(!model.is_poisoned());

    // The next event is handled as in a machine that never failed.
    model.disarm();

    let step = model.handle(to_beside);

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(step.trace, [event("Deep"), exit("Deep"), entry("Beside")]);
    assert_eq!(
        model.configuration().cloned(),
        active(&["Outer", "Inner", "Beside"])
    );
}

#[test]
fn failing_handler_of_a_composite_state_stops_selection_and_the_machine_stays_active() {
    let mut rig = Rig::new(to_deep());
    let handled_by_outer = rig.event(&[("Outer", Answer::Handled)]);
    let mut model = rig.started_failing_on(event("Inner"));

    let step = model.handle(handled_by_outer);

    assert_eq!(
        step.result,
        Err(Failure::Selection {
            error: event("Inner"),
            event: handled_by_outer
        })
    );
    assert_eq!(step.trace, [event("Deep"), event("Inner")]);
    assert_eq!(
        model.configuration().cloned(),
        active(&["Outer", "Inner", "Deep"])
    );

    // The configuration is unchanged, so the same event can run again.
    model.disarm();

    let step = model.handle(handled_by_outer);

    assert_eq!(step.result, Ok(Response::Consumed));
    assert_eq!(step.trace, [event("Deep"), event("Inner"), event("Outer")]);
}

// MARK: Failure during execution

/// Runs a transition from `Deep` to `Idle` with the effect `Taken` in a model
/// that fails on `call`.
fn failing_transition(call: Call) -> (Model, Step<Response, Failure>) {
    let mut rig = Rig::new(to_deep());
    let answers = rig.event(&[("Deep", to("Idle"))]);
    let mut model = rig.started_failing_on(call);
    let step = model.handle(answers);

    (model, step)
}

/// Asserts the failure of the call `call` that poisoned the machine.
fn assert_poisoned_by(model: &Model, step: &Step<Response, Failure>, call: Call) {
    assert_eq!(
        step.result,
        Err(Failure::Execution {
            error: call,
            recovered: false
        })
    );
    assert_eq!(model.configuration(), None);
    assert!(model.is_poisoned());
}

#[test]
fn failing_exit_of_the_leaf_stops_the_transition_and_poisons_the_machine() {
    let (model, step) = failing_transition(exit("Deep"));

    assert_poisoned_by(&model, &step, exit("Deep"));
    assert_eq!(step.trace, [event("Deep"), exit("Deep")]);
}

#[test]
fn failing_exit_of_a_composite_state_runs_no_further_exit_and_no_effect() {
    let (model, step) = failing_transition(exit("Inner"));

    assert_poisoned_by(&model, &step, exit("Inner"));
    assert_eq!(step.trace, [event("Deep"), exit("Deep"), exit("Inner")]);
}

#[test]
fn failing_effect_runs_no_entry_behavior() {
    let (model, step) = failing_transition(effect("Taken"));

    assert_poisoned_by(&model, &step, effect("Taken"));
    assert_eq!(
        step.trace,
        [
            event("Deep"),
            exit("Deep"),
            exit("Inner"),
            exit("Outer"),
            effect("Taken"),
        ]
    );
}

#[test]
fn failing_entry_of_the_new_leaf_leaves_the_machine_without_a_configuration() {
    let (model, step) = failing_transition(entry("Idle"));

    assert_poisoned_by(&model, &step, entry("Idle"));
    assert_eq!(
        step.trace,
        [
            event("Deep"),
            exit("Deep"),
            exit("Inner"),
            exit("Outer"),
            effect("Taken"),
            entry("Idle"),
        ]
    );
}

// MARK: Failure at each behavior of a transition

/// Moves a model that fails on `call` from `Idle` to `Aux`, runs the
/// transition from `Aux` to `Shallow`, which exits two states, runs one effect
/// and enters two states, and returns the model and the result of the second
/// transition. The call does not occur before the second transition.
fn failing_leaving_side(call: Call) -> (Model, Step<Response, Failure>) {
    let mut rig = Rig::new(Target::vertex("Idle"));
    let entering = rig.event(&[("Idle", to_plain("Aux"))]);
    let leaving = rig.event(&[("Aux", to("Shallow"))]);
    let mut model = rig.started_failing_on(call);

    assert_eq!(model.handle(entering).result, Ok(Response::Transitioned));
    assert_eq!(model.configuration().cloned(), active(&["Side", "Aux"]));

    let step = model.handle(leaving);

    (model, step)
}

#[test]
fn failure_of_the_first_exit_stops_the_step_before_the_second_exit() {
    let (model, step) = failing_leaving_side(exit("Aux"));

    assert_poisoned_by(&model, &step, exit("Aux"));
    assert_eq!(step.trace, [event("Aux"), exit("Aux")]);
}

#[test]
fn failure_of_the_second_exit_stops_the_step_before_the_effect() {
    let (model, step) = failing_leaving_side(exit("Side"));

    assert_poisoned_by(&model, &step, exit("Side"));
    assert_eq!(step.trace, [event("Aux"), exit("Aux"), exit("Side")]);
}

#[test]
fn failure_of_the_effect_stops_the_step_before_the_first_entry() {
    let (model, step) = failing_leaving_side(effect("Taken"));

    assert_poisoned_by(&model, &step, effect("Taken"));
    assert_eq!(
        step.trace,
        [event("Aux"), exit("Aux"), exit("Side"), effect("Taken")]
    );
}

#[test]
fn failure_of_the_first_entry_stops_the_step_before_the_second_entry() {
    let (model, step) = failing_leaving_side(entry("Outer"));

    assert_poisoned_by(&model, &step, entry("Outer"));
    assert_eq!(
        step.trace,
        [
            event("Aux"),
            exit("Aux"),
            exit("Side"),
            effect("Taken"),
            entry("Outer"),
        ]
    );
}

#[test]
fn failure_of_the_second_entry_removes_the_leaf_that_was_being_entered() {
    let (model, step) = failing_leaving_side(entry("Shallow"));

    assert_poisoned_by(&model, &step, entry("Shallow"));
    assert_eq!(
        step.trace,
        [
            event("Aux"),
            exit("Aux"),
            exit("Side"),
            effect("Taken"),
            entry("Outer"),
            entry("Shallow"),
        ]
    );
}

// MARK: Machine without a configuration

#[test]
fn machine_without_a_configuration_rejects_the_event_and_calls_no_function() {
    let mut rig = Rig::new(to_deep());
    let answers = rig.event(&[("Deep", to("Idle"))]);
    let handled_by_outer = rig.event(&[("Outer", Answer::Handled)]);
    let mut model = rig.started_failing_on(exit("Deep"));

    assert!(model.handle(answers).result.is_err());

    let step = model.handle(handled_by_outer);

    assert_eq!(
        step.result,
        Err(Failure::Rejected {
            event: handled_by_outer,
            reason: Rejection::Poisoned
        })
    );
    assert_eq!(step.trace, []);
}

#[test]
fn machine_whose_initial_transition_failed_rejects_the_event() {
    let mut rig = Rig::new(to_outer());
    let handled_by_outer = rig.event(&[("Outer", Answer::Handled)]);
    let mut model = rig.model();

    model.arm(entry("Deep"));

    let init = model.init();

    assert_eq!(
        init.result,
        Err(Failed {
            error: entry("Deep"),
            recovered: false
        })
    );

    let step = model.handle(handled_by_outer);

    assert_eq!(
        step.result,
        Err(Failure::Rejected {
            event: handled_by_outer,
            reason: Rejection::Poisoned
        })
    );
    assert_eq!(step.trace, []);
}

// MARK: Failure in the initial transition

/// Runs the initial transition `to_outer` in a model that fails on `call`.
fn failing_init(call: Call) -> (Model, Step<(), Failed>) {
    let mut model = Rig::new(to_outer()).model();

    model.arm(call);

    let step = model.init();

    (model, step)
}

#[test]
fn failing_effect_stops_init_before_any_entry_behavior() {
    let (model, step) = failing_init(effect("Start"));

    assert_eq!(
        step.result,
        Err(Failed {
            error: effect("Start"),
            recovered: false
        })
    );
    assert_eq!(step.trace, [effect("Start")]);
    assert_eq!(model.configuration(), None);
    assert!(model.is_poisoned());
}

#[test]
fn failing_composite_entry_stops_init_before_its_initial_effect() {
    let (model, step) = failing_init(entry("Outer"));

    assert_eq!(
        step.result,
        Err(Failed {
            error: entry("Outer"),
            recovered: false
        })
    );
    assert_eq!(step.trace, [effect("Start"), entry("Outer")]);
    assert!(model.is_poisoned());
}

#[test]
fn failing_entry_of_the_initial_leaf_returns_the_error_and_a_poisoned_machine() {
    let (model, step) = failing_init(entry("Deep"));

    assert_eq!(
        step.result,
        Err(Failed {
            error: entry("Deep"),
            recovered: false
        })
    );
    assert_eq!(
        step.trace,
        [
            effect("Start"),
            entry("Outer"),
            effect("OuterInitial"),
            entry("Inner"),
            effect("InnerInitial"),
            entry("Deep"),
        ]
    );
    assert_eq!(model.configuration(), None);
    assert!(model.is_poisoned());
}

// MARK: Failure of a completion function

/// Returns the answers that move `Beside` to `Idle`, and the rig whose
/// initial leaf is `Beside` and whose `Idle` has a completion function that
/// answers `Unhandled`.
fn entering_idle() -> (Rig, Event) {
    let mut rig = Rig::new(Target::vertex("Beside")).completing("Idle", Answer::Unhandled);
    let answers = rig.event(&[("Beside", to_plain("Idle"))]);

    (rig, answers)
}

#[test]
fn failing_completion_after_a_transition_keeps_the_entered_state_and_consumes_the_event() {
    let (mut rig, answers) = entering_idle();
    let handled_by_idle = rig.event(&[("Idle", Answer::Handled)]);
    let mut model = rig.started_failing_on(completion("Idle"));

    let step = model.handle(answers);

    assert_eq!(
        step.result,
        Err(Failure::Completion {
            error: completion("Idle")
        })
    );
    assert_eq!(
        step.trace,
        [
            event("Beside"),
            exit("Beside"),
            exit("Inner"),
            exit("Outer"),
            entry("Idle"),
            completion("Idle"),
        ]
    );
    assert_eq!(model.configuration().cloned(), active(&["Idle"]));
    assert!(!model.is_poisoned());

    // The next event is handled by the entered state, and the completion
    // function is not called again.
    model.disarm();

    let step = model.handle(handled_by_idle);

    assert_eq!(step.result, Ok(Response::Consumed));
    assert_eq!(step.trace, [event("Idle")]);
}

#[test]
fn failing_completion_in_a_chain_keeps_the_state_that_the_chain_entered_last() {
    let mut rig = Rig::new(Target::vertex("Beside"))
        .completing("Idle", to("Shallow"))
        .completing("Shallow", to_plain("Aux"));
    let answers = rig.event(&[("Beside", to_plain("Idle"))]);
    let mut model = rig.started_failing_on(completion("Shallow"));

    let step = model.handle(answers);

    assert_eq!(
        step.result,
        Err(Failure::Completion {
            error: completion("Shallow")
        })
    );
    assert_eq!(
        step.trace,
        [
            event("Beside"),
            exit("Beside"),
            exit("Inner"),
            exit("Outer"),
            entry("Idle"),
            completion("Idle"),
            exit("Idle"),
            effect("Taken"),
            entry("Outer"),
            entry("Shallow"),
            completion("Shallow"),
        ]
    );
    assert_eq!(
        model.configuration().cloned(),
        active(&["Outer", "Shallow"])
    );
    assert!(!model.is_poisoned());
}

#[test]
fn failing_completion_during_init_returns_the_active_machine() {
    let mut model = Rig::new(Target::vertex("Idle"))
        .completing("Idle", Answer::Unhandled)
        .model();

    model.arm(completion("Idle"));

    let step = model.init();

    assert_eq!(
        step.result,
        Err(Failed {
            error: completion("Idle"),
            recovered: true
        })
    );
    assert_eq!(step.trace, [entry("Idle"), completion("Idle")]);
    assert_eq!(model.configuration().cloned(), active(&["Idle"]));
    assert!(!model.is_poisoned());
}

#[test]
fn failing_entry_in_a_completion_transition_poisons_the_machine() {
    let mut rig = Rig::new(Target::vertex("Beside"))
        .completing("Idle", to("Shallow"))
        .completing("Shallow", to_plain("Aux"));
    let answers = rig.event(&[("Beside", to_plain("Idle"))]);
    let mut model = rig.started_failing_on(entry("Shallow"));

    let step = model.handle(answers);

    assert_eq!(
        step.result,
        Err(Failure::Execution {
            error: entry("Shallow"),
            recovered: false
        })
    );
    assert_eq!(
        step.trace,
        [
            event("Beside"),
            exit("Beside"),
            exit("Inner"),
            exit("Outer"),
            entry("Idle"),
            completion("Idle"),
            exit("Idle"),
            effect("Taken"),
            entry("Outer"),
            entry("Shallow"),
        ]
    );
    assert_eq!(model.configuration(), None);
    assert!(model.is_poisoned());
}
