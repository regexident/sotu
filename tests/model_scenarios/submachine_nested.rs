//! A submachine state whose child has a submachine state of its own.
//!
//! ```plain
//! top:    Frame (composite)
//!           Hosted (submachine state of middle)
//! middle: Nested (submachine state of inner)
//! inner:  Run
//! ```
//!
//! Every state has an entry and an exit behavior. An event kind goes down to
//! `Run` only if the event map of each level projects it.

use crate::model::{
    Answer, Configuration, Description, Event, Model, Response, Rule, Target, Termination, Vertex,
};
use crate::rig::{effect, entry, event as handler, exit};

/// Handled by `Run`.
const PING: u32 = 1;

/// `Run` goes to the terminate pseudostate.
const STOP: u32 = 2;

/// Handled by `Nested`. The event map of `Nested` does not project it.
const OWN: u32 = 3;

/// Answered by no state, and projected by the event map of `Hosted` only.
const STRAY: u32 = 4;

/// `Frame` goes to `Outside`. No event map projects it.
const LEAVE: u32 = 5;

fn event(kind: u32) -> Event {
    Event { kind, bits: 0 }
}

fn inner() -> Description {
    Description::new(Target::vertex("Run")).with(
        Vertex::simple("Run")
            .with_entry()
            .with_exit()
            .on(Rule::on_kind(PING, Answer::Handled))
            .on(Rule::on_kind(
                STOP,
                Answer::Transition(Target::terminate().with_effect("inner.stop")),
            )),
    )
}

fn middle() -> Description {
    Description::new(Target::vertex("Nested")).with(
        Vertex::submachine("Nested", inner(), [PING, STOP])
            .with_entry()
            .with_exit()
            .on(Rule::on_kind(OWN, Answer::Handled)),
    )
}

fn top() -> Description {
    Description::new(Target::vertex("Hosted"))
        .with(
            Vertex::composite("Frame", Target::vertex("Hosted"))
                .with_entry()
                .with_exit()
                .on(Rule::on_kind(
                    LEAVE,
                    Answer::Transition(Target::vertex("Outside").with_effect("left")),
                )),
        )
        .with(Vertex::simple("Outside").with_entry().with_exit())
        .with(
            Vertex::submachine("Hosted", middle(), [PING, STOP, OWN, STRAY])
                .inside("Frame")
                .with_entry()
                .with_exit(),
        )
}

fn started() -> (Model, Vec<crate::model::Call>) {
    let mut model = Model::new(top());
    let step = model.init();

    assert_eq!(step.result, Ok(()), "the initial transition fails");

    (model, step.trace)
}

#[test]
fn entering_the_outer_submachine_state_enters_each_level_in_order() {
    let (model, trace) = started();

    assert_eq!(
        trace,
        [
            entry("Frame"),
            entry("Hosted"),
            entry("Nested"),
            entry("Run")
        ]
    );
    assert_eq!(
        model.configuration().cloned(),
        Some(
            Configuration::of(&["Frame", "Hosted"]).with_inside(
                Configuration::of(&["Nested"]).with_inside(Configuration::of(&["Run"]))
            )
        )
    );
}

#[test]
fn an_event_goes_down_through_each_level_and_stops_at_the_state_that_handles_it() {
    let (mut model, _) = started();

    let ping = model.handle(event(PING));
    let own = model.handle(event(OWN));

    assert_eq!(ping.result, Ok(Response::Consumed));
    assert_eq!(ping.trace, [handler("Run")]);
    // `Run` does not see `OWN`, so the submachine state of the middle machine
    // handles it.
    assert_eq!(own.result, Ok(Response::Consumed));
    assert_eq!(own.trace, [handler("Nested")]);
}

#[test]
fn an_event_that_each_level_leaves_unhandled_comes_back_up_through_each_level() {
    let (mut model, _) = started();

    let step = model.handle(event(STRAY));

    assert_eq!(step.result, Ok(Response::Discarded));
    assert_eq!(
        step.trace,
        [handler("Nested"), handler("Hosted"), handler("Frame")]
    );
}

#[test]
fn terminate_at_the_second_level_ends_the_root_without_any_exit_behavior() {
    let (mut model, _) = started();

    let step = model.handle(event(STOP));

    assert_eq!(step.result, Ok(Response::Terminated));
    assert_eq!(step.trace, [handler("Run"), effect("inner.stop")]);
    assert_eq!(model.configuration(), None);
    assert!(!model.is_poisoned());
    assert_eq!(model.termination(), Some(Termination::Terminated));
}

#[test]
fn leaving_the_frame_exits_each_level_from_the_inside_out() {
    let (mut model, _) = started();

    let step = model.handle(event(LEAVE));

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        [
            handler("Hosted"),
            handler("Frame"),
            exit("Run"),
            exit("Nested"),
            exit("Hosted"),
            exit("Frame"),
            effect("left"),
            entry("Outside"),
        ]
    );
    assert_eq!(
        model.configuration().cloned(),
        Some(Configuration::of(&["Outside"]))
    );
}

#[test]
fn a_reset_drops_each_level_without_exit_behaviors_and_enters_each_level_again() {
    let (mut model, _) = started();

    let step = model.reset();

    assert_eq!(step.result, Ok(()));
    assert_eq!(
        step.trace,
        [
            entry("Frame"),
            entry("Hosted"),
            entry("Nested"),
            entry("Run")
        ]
    );
}
