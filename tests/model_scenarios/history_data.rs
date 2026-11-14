//! The data of a simple state in the history of a composite state.
//!
//! The composite state `Shelf` records shallow history. `Idle` is in the top
//! region. `Resting` and `Counting` are in `Shelf`, and `Counting` holds a
//! counter, whose drop is part of the trace. The record holds a copy of the
//! counter, so the drop of the state that exits is the only drop that the trace
//! shows until the restored state exits.
//!
//! `Shelf` has an exit behavior, so that a trace shows whether the data of the
//! leaf drops before or after the exit of `Shelf`. The choice `Leave` lies in
//! `Shelf` and goes to `Idle`.

use crate::model::{
    Active, Answer, Branch, Call, Configuration, Data, Description, Event, HistoryKind, Model,
    Response, Rule, Target, Vertex,
};
use crate::rig::{active, choice, effect, entry, event, exit};

const START: u32 = 0;
const INCREMENT: u32 = 1;
const STOP: u32 = 2;
const RESUME: u32 = 3;
const LEAVE: u32 = 4;

fn input(kind: u32, bits: u32) -> Event {
    Event { kind, bits }
}

/// Returns the machine in `Idle`.
fn shelf() -> Model {
    let counting = Target::vertex("Counting").with_data(Data::Payload);
    let description = Description::new(Target::vertex("Idle"))
        .with(
            Vertex::simple("Idle")
                .on(Rule::on_kind(START, Answer::Transition(counting)))
                .on(Rule::on_kind(
                    RESUME,
                    Answer::Transition(Target::history("Shelf")),
                )),
        )
        .with(
            Vertex::composite("Shelf", Target::vertex("Resting"))
                .with_history(HistoryKind::Shallow, None)
                .with_exit(),
        )
        .with(Vertex::simple("Resting").inside("Shelf"))
        .with(
            Vertex::choice(
                "Leave",
                [Branch::to(Target::vertex("Idle").with_effect("Moved"))],
            )
            .inside("Shelf"),
        )
        .with(
            Vertex::simple("Counting")
                .inside("Shelf")
                .with_data()
                .with_entry()
                .with_exit()
                .on(Rule::on_kind(INCREMENT, Answer::Handled).bumping(1))
                .on(Rule::on_kind(
                    STOP,
                    Answer::Transition(Target::vertex("Idle")),
                ))
                .on(Rule::on_kind(
                    LEAVE,
                    Answer::Transition(Target::vertex("Leave")),
                )),
        );
    let mut model = Model::new(description);

    assert_eq!(model.init().result, Ok(()));

    model
}

/// Returns the machine after `Counting` started at 5, counted twice and then
/// stopped.
fn stopped() -> Model {
    let mut model = shelf();

    for event in [
        input(START, 5),
        input(INCREMENT, 0),
        input(INCREMENT, 0),
        input(STOP, 0),
    ] {
        assert!(model.handle(event).result.is_ok());
    }

    model
}

#[test]
fn history_restores_the_data_of_the_state_that_exited_and_the_entry_behavior_sees_it() {
    let mut model = shelf();

    for event in [input(START, 5), input(INCREMENT, 0), input(INCREMENT, 0)] {
        assert!(model.handle(event).result.is_ok());
    }

    let step = model.handle(input(STOP, 0));

    // The exit of the state drops its data before `Shelf` exits. The record
    // holds a copy, which stays alive.
    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        [
            event("Counting").with_data(7),
            exit("Counting").with_data(7),
            Call::dropped("Counting", 7),
            exit("Shelf"),
        ]
    );
    assert_eq!(model.configuration().cloned(), active(&["Idle"]));

    let step = model.handle(input(RESUME, 0));

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(step.trace, [event("Idle"), entry("Counting").with_data(7)]);
    assert_eq!(
        model.configuration().cloned(),
        Some(Configuration {
            active: vec![Active::new("Shelf"), Active::new("Counting").with_data(7)],
            inside: None,
        })
    );
}

#[test]
fn leaf_that_leaves_through_a_choice_drops_its_data_before_the_choice_function_runs() {
    let mut model = shelf();

    for event in [input(START, 5), input(INCREMENT, 0)] {
        assert!(model.handle(event).result.is_ok());
    }

    let step = model.handle(input(LEAVE, 0));

    // `Shelf` has history and stays active during the first segment. The step
    // recorded the leaf before its exit behavior ran, so the data of the leaf
    // drops after the exit behavior, as for each other target.
    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        [
            event("Counting").with_data(6),
            exit("Counting").with_data(6),
            Call::dropped("Counting", 6),
            choice("Leave"),
            exit("Shelf"),
            effect("Moved"),
        ]
    );
    assert_eq!(model.configuration().cloned(), active(&["Idle"]));

    let step = model.handle(input(RESUME, 0));

    assert_eq!(step.trace, [event("Idle"), entry("Counting").with_data(6)]);
}

#[test]
fn reset_removes_the_data_of_the_record_and_the_next_history_target_enters_by_default() {
    let mut model = stopped();

    assert_eq!(model.reset().result, Ok(()));

    let step = model.handle(input(RESUME, 0));

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(step.trace, [event("Idle")]);
    assert_eq!(
        model.configuration().cloned(),
        active(&["Shelf", "Resting"])
    );
}
