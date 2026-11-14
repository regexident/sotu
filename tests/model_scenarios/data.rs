//! The data that a simple state holds in its variant.
//!
//! The machine in this file has two states. `Idle` holds no data. `Counting`
//! holds a counter, whose drop is part of the trace. The scenarios are those of
//! the data test of the engine, whose log has no entry for the handler of
//! `Idle`. The trace of the model has one, because the model records every
//! call of a handler.

use crate::model::{
    Active, Answer, Call, Configuration, Data, Description, Event, Failure, Model, Response, Rule,
    Target, Termination, Vertex,
};
use crate::rig::{active, effect, entry, event, exit};

const START: u32 = 0;
const INCREMENT: u32 = 1;
const STOP: u32 = 2;
const RESTART: u32 = 3;
const QUIT: u32 = 4;

fn start(value: u32) -> Event {
    Event {
        kind: START,
        bits: value,
    }
}

fn restart(value: u32) -> Event {
    Event {
        kind: RESTART,
        bits: value,
    }
}

fn kind(kind: u32) -> Event {
    Event { kind, bits: 0 }
}

/// Returns the configuration in which `Counting` holds the counter `value`.
fn counting_with(value: u32) -> Option<Configuration> {
    Some(Configuration {
        active: vec![Active::new("Counting").with_data(value)],
        inside: None,
    })
}

fn counting_event(value: u32) -> Call {
    event("Counting").with_data(value)
}

fn counting_entry(value: u32) -> Call {
    entry("Counting").with_data(value)
}

fn counting_exit(value: u32) -> Call {
    exit("Counting").with_data(value)
}

fn counting_completion(value: u32) -> Call {
    Call::completion("Counting").with_data(value)
}

/// Returns the machine with the states `Idle` and `Counting`. If
/// `recovery_value` is `Some`, the recovery function enters `Counting` with a
/// counter that starts at this value.
fn tally(recovery_value: Option<u32>) -> Model {
    let moved = Target::vertex("Idle").with_effect("Moved");
    let counting = Target::vertex("Counting").with_data(Data::Payload);
    let idle = Vertex::simple("Idle").on(Rule::on_kind(START, Answer::Transition(counting)));
    let counting_state = Vertex::simple("Counting")
        .with_data()
        .with_entry()
        .with_exit()
        .with_completion([Rule::always(Answer::Unhandled)])
        .on(Rule::on_kind(INCREMENT, Answer::Handled).bumping(1))
        .on(Rule::on_kind(STOP, Answer::Transition(moved)))
        .on(Rule::on_kind(
            RESTART,
            Answer::Transition(counting.with_effect("Moved")),
        ))
        .on(Rule::on_kind(
            QUIT,
            Answer::Transition(Target::exit("Left").with_effect("Moved")),
        ));
    let mut description = Description::new(Target::vertex("Idle"))
        .with(idle)
        .with(counting_state);

    if let Some(value) = recovery_value {
        description =
            description.with_recovery(Target::vertex("Counting").with_data(Data::Fixed(value)));
    }

    Model::new(description)
}

/// Returns the machine in `Idle`.
fn idle(recovery_value: Option<u32>) -> Model {
    let mut model = tally(recovery_value);

    assert_eq!(model.init().result, Ok(()));

    model
}

/// Returns the machine in `Counting` with a counter that starts at `value`.
fn counting(value: u32, recovery_value: Option<u32>) -> Model {
    let mut model = idle(recovery_value);

    assert_eq!(
        model.handle(start(value)).result,
        Ok(Response::Transitioned)
    );

    model
}

#[test]
fn data_of_the_target_is_visible_to_the_entry_behavior_and_the_completion_function() {
    let mut model = idle(None);

    let step = model.handle(start(5));

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        [event("Idle"), counting_entry(5), counting_completion(5)]
    );
    assert_eq!(model.configuration().cloned(), counting_with(5));
}

#[test]
fn changes_of_a_handler_persist_across_internal_transitions_and_reach_the_exit_behavior() {
    let mut model = counting(5, None);

    let first = model.handle(kind(INCREMENT));
    let second = model.handle(kind(INCREMENT));

    assert_eq!(first.result, Ok(Response::Consumed));
    assert_eq!(first.trace, [counting_event(5)]);
    assert_eq!(second.result, Ok(Response::Consumed));
    assert_eq!(second.trace, [counting_event(6)]);

    let third = model.handle(kind(STOP));

    assert_eq!(third.result, Ok(Response::Transitioned));
    assert_eq!(
        third.trace,
        [
            counting_event(7),
            counting_exit(7),
            Call::dropped("Counting", 7),
            effect("Moved"),
        ]
    );
    assert_eq!(model.configuration().cloned(), active(&["Idle"]));
}

#[test]
fn data_is_dropped_after_the_exit_behavior_and_before_the_effect() {
    let mut model = counting(3, None);

    let step = model.handle(kind(STOP));

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        [
            counting_event(3),
            counting_exit(3),
            Call::dropped("Counting", 3),
            effect("Moved"),
        ]
    );
    assert_eq!(model.configuration().cloned(), active(&["Idle"]));
}

#[test]
fn self_transition_replaces_the_data_after_the_exit_behavior_of_the_old_data() {
    let mut model = counting(5, None);

    let step = model.handle(restart(8));

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        [
            counting_event(5),
            counting_exit(5),
            Call::dropped("Counting", 5),
            effect("Moved"),
            counting_entry(8),
            counting_completion(8),
        ]
    );
    assert_eq!(model.configuration().cloned(), counting_with(8));
}

#[test]
fn transition_to_an_exit_point_drops_the_data_before_the_effect() {
    let mut model = counting(4, None);

    let step = model.handle(kind(QUIT));

    assert_eq!(step.result, Ok(Response::Terminated));
    assert_eq!(
        step.trace,
        [
            counting_event(4),
            counting_exit(4),
            Call::dropped("Counting", 4),
            effect("Moved"),
        ]
    );
    assert_eq!(model.termination(), Some(Termination::Exited("Left")));
}

#[test]
fn failing_exit_behavior_drops_the_data_and_leaves_no_configuration() {
    let mut model = counting(6, None);

    model.arm(Call::exit("Counting"));

    let step = model.handle(kind(STOP));

    assert_eq!(
        step.result,
        Err(Failure::Execution {
            error: counting_exit(6),
            recovered: false
        })
    );
    assert_eq!(
        step.trace,
        [
            counting_event(6),
            counting_exit(6),
            Call::dropped("Counting", 6),
        ]
    );
    assert!(model.is_poisoned());
}

#[test]
fn recovery_drops_the_data_of_the_abandoned_state_and_enters_the_target_with_new_data() {
    let mut model = counting(6, Some(100));

    model.arm(Call::exit("Counting"));

    let step = model.handle(kind(STOP));

    assert_eq!(
        step.result,
        Err(Failure::Execution {
            error: counting_exit(6),
            recovered: true
        })
    );
    assert_eq!(
        step.trace,
        [
            counting_event(6),
            counting_exit(6),
            Call::recovery(),
            Call::dropped("Counting", 6),
            counting_entry(100),
            counting_completion(100),
        ]
    );

    // The machine handles the next event with the data of the recovery target.
    model.disarm();

    let step = model.handle(kind(INCREMENT));

    assert_eq!(step.result, Ok(Response::Consumed));
    assert_eq!(step.trace, [counting_event(100)]);
    assert_eq!(model.configuration().cloned(), counting_with(101));
}
