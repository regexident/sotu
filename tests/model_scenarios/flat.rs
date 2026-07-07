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
