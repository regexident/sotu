//! The flat machines of the scenario tests: a lamp, a kiln, a toaster, an oven,
//! a washer and a counter. None of them has a composite state.
//!
//! The engine tests of these machines log some behaviors and no handlers. A
//! test here compares the calls of the other behaviors with that log, and it
//! says so where it drops the calls of the handlers from the trace of the
//! model.

use crate::model::{
    Active, Answer, Call, CallKind, Configuration, Data, Description, Event, Failure, Model,
    Response, Rule, Target, Vertex,
};
use crate::rig::{active, completion, effect, entry, event, exit};

fn kind(kind: u32) -> Event {
    Event { kind, bits: 0 }
}

fn go(name: &'static str) -> Answer {
    Answer::Transition(Target::vertex(name))
}

fn go_with(name: &'static str, effect: &'static str) -> Answer {
    Answer::Transition(Target::vertex(name).with_effect(effect))
}

/// Returns the trace without the calls of the handlers.
fn behaviors(trace: &[Call]) -> Vec<Call> {
    trace
        .iter()
        .copied()
        .filter(|call| call.kind != CallKind::Event)
        .collect()
}

// MARK: Lamp

const PRESS: u32 = 0;
const DIM: u32 = 1;
const OTHER: u32 = 2;

/// The lamp: `Off` and `On`, and the events `Press`, `Dim` and `Other`.
fn lamp() -> Model {
    let rules = |press: &'static str| {
        [
            Rule::on_kind(PRESS, go(press)),
            Rule::on_kind(DIM, Answer::Handled),
            Rule::on_kind(OTHER, Answer::Unhandled),
        ]
    };
    let mut off = Vertex::simple("Off");
    let mut on = Vertex::simple("On");

    off.handler.extend(rules("On"));
    on.handler.extend(rules("Off"));

    let mut model = Model::new(Description::new(Target::vertex("Off")).with(off).with(on));

    assert_eq!(model.init().trace, []);

    model
}

/// Sends `events` to `model` and returns the response and the leaf after each
/// one, and the number of calls of the handler of `Off`.
fn drive(model: &mut Model, events: &[u32]) -> (Vec<(Response, &'static str)>, usize) {
    let mut outcomes = Vec::new();
    let mut handler_calls = 0;

    for &event_kind in events {
        let step = model.handle(kind(event_kind));
        let leaf = model
            .configuration()
            .and_then(|configuration| configuration.leaf());

        handler_calls += step
            .trace
            .iter()
            .filter(|call| **call == event("Off"))
            .count();
        outcomes.push((
            step.result.expect("the lamp cannot fail"),
            leaf.unwrap_or("None"),
        ));
    }

    (outcomes, handler_calls)
}

#[test]
fn lamp_answers_the_events_with_the_traces_of_the_generated_and_the_hand_written_machine() {
    let mut model = lamp();

    let (outcomes, handler_calls) =
        drive(&mut model, &[DIM, OTHER, PRESS, DIM, OTHER, PRESS, PRESS]);

    assert_eq!(
        outcomes,
        [
            (Response::Consumed, "Off"),
            (Response::Discarded, "Off"),
            (Response::Transitioned, "On"),
            (Response::Consumed, "On"),
            (Response::Discarded, "On"),
            (Response::Transitioned, "Off"),
            (Response::Transitioned, "On"),
        ]
    );
    assert_eq!(handler_calls, 4);
}

#[test]
fn lamp_handler_of_the_active_state_answers_the_event_it_receives() {
    let mut model = lamp();

    let (outcomes, handler_calls) = drive(&mut model, &[PRESS, OTHER, DIM, PRESS]);

    assert_eq!(
        outcomes,
        [
            (Response::Transitioned, "On"),
            (Response::Discarded, "On"),
            (Response::Consumed, "On"),
            (Response::Transitioned, "Off"),
        ]
    );
    // Only the first event reaches the handler of `Off`.
    assert_eq!(handler_calls, 1);
}

#[test]
fn lamp_reset_returns_to_the_initial_state_without_a_call() {
    let mut model = lamp();

    drive(&mut model, &[PRESS]);

    assert_eq!(model.configuration().cloned(), active(&["On"]));

    let step = model.reset();

    assert_eq!(step.result, Ok(()));
    assert_eq!(step.trace, []);
    assert_eq!(model.configuration().cloned(), active(&["Off"]));
}

// MARK: Kiln

const HEAT_WARM: u32 = 1;
const HEAT_FRAGILE: u32 = 2;
const HEAT_SETTLE: u32 = 3;
const HEAT_EFFECT: u32 = 4;
const HEAT_IDLE: u32 = 5;
const COOL: u32 = 6;

/// The kiln: functions that can fail in each kind of behavior.
fn kiln() -> Model {
    let description = Description::new(Target::vertex("Cold"))
        .with(
            Vertex::simple("Cold")
                .on(Rule::on_kind(HEAT_WARM, go("Warm")))
                .on(Rule::on_kind(HEAT_FRAGILE, go("Fragile")))
                .on(Rule::on_kind(HEAT_SETTLE, go("Settle")))
                .on(Rule::on_kind(HEAT_EFFECT, go_with("Warm", "Blow")))
                .on(Rule::on_kind(HEAT_IDLE, Answer::Handled)),
        )
        .with(
            Vertex::simple("Warm")
                .with_entry()
                .with_exit()
                .on(Rule::on_kind(COOL, go("Cold")))
                .on(Rule::on_kind(HEAT_IDLE, Answer::Handled)),
        )
        .with(
            Vertex::simple("Fragile")
                .with_entry()
                .on(Rule::always(Answer::Handled)),
        )
        .with(
            Vertex::simple("Settle")
                .with_completion([Rule::always(Answer::Unhandled)])
                .on(Rule::always(Answer::Handled)),
        );
    let mut model = Model::new(description);

    assert_eq!(model.init().result, Ok(()));

    model
}

#[test]
fn kiln_handler_error_comes_back_with_the_event_and_an_unchanged_state() {
    let mut model = kiln();

    model.arm(event("Cold"));

    let step = model.handle(kind(HEAT_IDLE));

    assert_eq!(
        step.result,
        Err(Failure::Selection {
            error: event("Cold"),
            event: kind(HEAT_IDLE)
        })
    );
    assert_eq!(model.configuration().cloned(), active(&["Cold"]));
    assert!(!model.is_poisoned());

    model.disarm();

    assert_eq!(
        model.handle(kind(HEAT_WARM)).result,
        Ok(Response::Transitioned)
    );
    assert_eq!(model.configuration().cloned(), active(&["Warm"]));
}

#[test]
fn kiln_entry_error_poisons_the_machine_without_recovery() {
    let mut model = kiln();

    model.arm(entry("Fragile"));

    let step = model.handle(kind(HEAT_FRAGILE));

    assert_eq!(
        step.result,
        Err(Failure::Execution {
            error: entry("Fragile"),
            recovered: false
        })
    );
    assert!(model.is_poisoned());
    assert_eq!(model.configuration(), None);
}

#[test]
fn kiln_exit_error_poisons_the_machine_without_recovery() {
    let mut model = kiln();

    model.arm(exit("Warm"));

    assert_eq!(
        model.handle(kind(HEAT_WARM)).result,
        Ok(Response::Transitioned)
    );

    let step = model.handle(kind(COOL));

    assert_eq!(
        step.result,
        Err(Failure::Execution {
            error: exit("Warm"),
            recovered: false
        })
    );
    assert!(model.is_poisoned());
}

#[test]
fn kiln_effect_error_poisons_the_machine_before_the_entry_behavior_runs() {
    let mut model = kiln();

    model.arm(effect("Blow"));

    let step = model.handle(kind(HEAT_EFFECT));

    assert_eq!(
        step.result,
        Err(Failure::Execution {
            error: effect("Blow"),
            recovered: false
        })
    );
    // The effect runs before the entry behavior, so the entry behavior of the
    // target did not run.
    assert_eq!(step.trace, [event("Cold"), effect("Blow")]);
    assert!(model.is_poisoned());
}

#[test]
fn kiln_completion_error_keeps_the_machine_in_the_entered_state() {
    let mut model = kiln();

    model.arm(completion("Settle"));

    let step = model.handle(kind(HEAT_SETTLE));

    assert_eq!(
        step.result,
        Err(Failure::Completion {
            error: completion("Settle")
        })
    );
    assert_eq!(model.configuration().cloned(), active(&["Settle"]));
    assert!(!model.is_poisoned());
}

// MARK: Toaster

const TOAST: u32 = 0;
const POP: u32 = 1;
const STOP: u32 = 2;

/// The toaster: the effects `Preheat` and `Cool` and the behaviors of two
/// states.
fn toaster() -> Model {
    let description = Description::new(Target::vertex("Idle"))
        .with(
            Vertex::simple("Idle")
                .with_exit()
                .on(Rule::on_kind(TOAST, go_with("Toasting", "Preheat")))
                .on(Rule::on_kind(POP, go("Toasting"))),
        )
        .with(
            Vertex::simple("Toasting")
                .with_entry()
                .with_exit()
                .on(Rule::on_kind(STOP, go_with("Idle", "Cool")))
                .on(Rule::always(Answer::Handled)),
        );
    let mut model = Model::new(description);

    assert_eq!(model.init().result, Ok(()));

    model
}

#[test]
fn effect_runs_between_the_exit_and_the_entry_behavior() {
    let mut model = toaster();

    let step = model.handle(kind(TOAST));

    assert_eq!(
        behaviors(&step.trace),
        [exit("Idle"), effect("Preheat"), entry("Toasting")]
    );
}

#[test]
fn each_transition_passes_its_own_effect_to_the_function() {
    let mut model = toaster();
    let mut calls = Vec::new();

    for event_kind in [TOAST, STOP, TOAST] {
        calls.extend(behaviors(&model.handle(kind(event_kind)).trace));
    }

    assert_eq!(
        calls,
        [
            exit("Idle"),
            effect("Preheat"),
            entry("Toasting"),
            exit("Toasting"),
            effect("Cool"),
            exit("Idle"),
            effect("Preheat"),
            entry("Toasting"),
        ]
    );
}

#[test]
fn transition_without_an_effect_calls_no_effect_function() {
    let mut model = toaster();

    let step = model.handle(kind(POP));

    assert_eq!(behaviors(&step.trace), [exit("Idle"), entry("Toasting")]);
}

// MARK: Oven

const HOT: u32 = 0;
const BURN: u32 = 1;

#[test]
fn effect_function_error_comes_back_as_an_execution_failure() {
    let description = Description::new(Target::vertex("Off"))
        .with(
            Vertex::simple("Off")
                .on(Rule::on_kind(HOT, go_with("On", "Hot")))
                .on(Rule::on_kind(BURN, go_with("On", "Burn"))),
        )
        .with(Vertex::simple("On").on(Rule::always(Answer::Handled)));
    let mut model = Model::new(description);

    assert_eq!(model.init().result, Ok(()));
    assert_eq!(model.handle(kind(HOT)).result, Ok(Response::Transitioned));
    assert_eq!(model.configuration().cloned(), active(&["On"]));
    assert_eq!(model.reset().result, Ok(()));

    model.arm(effect("Burn"));

    let step = model.handle(kind(BURN));

    assert_eq!(
        step.result,
        Err(Failure::Execution {
            error: effect("Burn"),
            recovered: false
        })
    );
    assert!(model.is_poisoned());
}

// MARK: Washer

const START: u32 = 0;
const WORK: u32 = 1;
const SKIP: u32 = 2;
const WASH_STOP: u32 = 3;

/// The washer: a state for each combination of an entry behavior, an exit
/// behavior and a completion function. The completion function of `Skim` of
/// the engine test reads a counter of the machine. This one answers the
/// `Unhandled` that the engine test gets for its first entry.
fn washer() -> Model {
    let description = Description::new(Target::vertex("Idle"))
        .with(
            Vertex::simple("Idle")
                .with_entry()
                .with_exit()
                .on(Rule::on_kind(START, go("Rinse")))
                .on(Rule::on_kind(WORK, go("Busy")))
                .on(Rule::on_kind(SKIP, go("Skim"))),
        )
        .with(
            Vertex::simple("Rinse")
                .with_entry()
                .with_completion([Rule::always(go("Idle"))]),
        )
        .with(Vertex::simple("Skim").with_completion([Rule::always(Answer::Unhandled)]))
        .with(
            Vertex::simple("Busy")
                .with_exit()
                .on(Rule::on_kind(WASH_STOP, go("Idle")))
                .on(Rule::always(Answer::Handled)),
        );

    Model::new(description)
}

/// Runs the washer through `events` and returns the calls of its behaviors,
/// the initial transition included, and the leaf at the end.
fn wash(events: &[u32]) -> (Vec<Call>, Option<&'static str>) {
    let mut model = washer();
    let mut calls = behaviors(&model.init().trace);

    for &event_kind in events {
        calls.extend(behaviors(&model.handle(kind(event_kind)).trace));
    }

    (
        calls,
        model
            .configuration()
            .and_then(|configuration| configuration.leaf()),
    )
}

#[test]
fn entry_behavior_runs_when_a_transition_enters_the_state_and_exit_behavior_when_it_leaves() {
    let (calls, leaf) = wash(&[WORK, WORK, WASH_STOP]);

    assert_eq!(
        calls,
        [entry("Idle"), exit("Idle"), exit("Busy"), entry("Idle")]
    );
    assert_eq!(leaf, Some("Idle"));
}

#[test]
fn entry_behavior_of_the_initial_state_runs_in_init() {
    let (calls, leaf) = wash(&[]);

    assert_eq!(calls, [entry("Idle")]);
    assert_eq!(leaf, Some("Idle"));
}

#[test]
fn state_without_an_entry_function_runs_none_on_entry() {
    let (calls, leaf) = wash(&[WORK]);

    assert_eq!(calls, [entry("Idle"), exit("Idle")]);
    assert_eq!(leaf, Some("Busy"));
}

#[test]
fn completion_function_runs_right_after_the_entry_behavior_and_its_transition_is_taken() {
    let (calls, leaf) = wash(&[START]);

    assert_eq!(
        calls,
        [
            entry("Idle"),
            exit("Idle"),
            entry("Rinse"),
            completion("Rinse"),
            entry("Idle"),
        ]
    );
    assert_eq!(leaf, Some("Idle"));
}

#[test]
fn completion_function_of_a_state_without_entry_behavior_runs_on_entry() {
    let (calls, leaf) = wash(&[SKIP]);

    assert_eq!(calls, [entry("Idle"), exit("Idle"), completion("Skim")]);
    assert_eq!(leaf, Some("Skim"));
}

// MARK: Counter

const ADD: u32 = 0;
const COUNTER_STOP: u32 = 1;
const COUNTER_RESTART: u32 = 2;

/// The counter: `Counting` holds a count that starts at 5. The behaviors that
/// the engine test names `begin` and `finish` are its entry and exit behavior.
fn counter() -> (Model, Vec<Call>) {
    let description = Description::new(Target::vertex("Counting").with_data(Data::Fixed(5)))
        .with(
            Vertex::simple("Counting")
                .with_data()
                .with_entry()
                .with_exit()
                .on(Rule::on_kind(ADD, Answer::Handled).bumping(1))
                .on(Rule::on_kind(COUNTER_STOP, go("Done"))),
        )
        .with(Vertex::simple("Done").on(Rule::on_kind(
            COUNTER_RESTART,
            Answer::Transition(Target::vertex("Counting").with_data(Data::Payload)),
        )));
    let mut model = Model::new(description);
    let step = model.init();

    assert_eq!(step.result, Ok(()));

    (model, step.trace)
}

/// Returns the entry and exit behaviors in `trace`.
fn begin_and_finish(trace: &[Call]) -> Vec<Call> {
    trace
        .iter()
        .copied()
        .filter(|call| matches!(call.kind, CallKind::Entry | CallKind::Exit))
        .collect()
}

#[test]
fn counter_state_is_entered_with_its_data_and_the_exit_behavior_sees_the_final_value() {
    let (mut model, init) = counter();

    model.handle(kind(ADD));
    model.handle(kind(ADD));

    let step = model.handle(kind(COUNTER_STOP));
    let mut calls = begin_and_finish(&init);

    calls.extend(begin_and_finish(&step.trace));

    assert_eq!(
        calls,
        [
            entry("Counting").with_data(5),
            exit("Counting").with_data(7)
        ]
    );
    assert_eq!(model.configuration().cloned(), active(&["Done"]));
}

#[test]
fn counter_target_that_names_the_state_gives_the_data_that_the_entry_behavior_sees() {
    let (mut model, init) = counter();
    let mut calls = begin_and_finish(&init);

    calls.extend(begin_and_finish(&model.handle(kind(COUNTER_STOP)).trace));
    calls.extend(begin_and_finish(
        &model
            .handle(Event {
                kind: COUNTER_RESTART,
                bits: 40,
            })
            .trace,
    ));
    model.handle(kind(ADD));

    assert_eq!(
        calls,
        [
            entry("Counting").with_data(5),
            exit("Counting").with_data(5),
            entry("Counting").with_data(40),
        ]
    );
    assert_eq!(
        model.configuration().cloned(),
        Some(Configuration {
            active: vec![Active::new("Counting").with_data(41)],
            inside: None,
        })
    );
}
