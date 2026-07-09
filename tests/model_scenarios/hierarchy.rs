//! The machines with composite states, final states, exit points and a recovery
//! function of the scenario tests of the generated machines.
//!
//! The engine tests of these machines log the handlers that run. The final
//! states of the generated machines have no function, which agrees with the
//! model.

use crate::model::{
    Answer, Call, Description, Event, Failure, Model, Rejection, Response, Rule, Target,
    Termination, Vertex,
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

// MARK: Hierarchy

const SIBLING: u32 = 0;
const ASCEND: u32 = 1;
const REPEAT: u32 = 2;
const LOCAL_SIBLING: u32 = 3;
const DESCEND: u32 = 4;
const PING: u32 = 5;
const LEAVE: u32 = 6;
const ENTER: u32 = 7;

/// `Idle`, and `Outer` with `Inner` with `Deep` and `Beside`.
fn hierarchy() -> Description {
    Description::new(Target::vertex("Outer").with_effect("Start"))
        .with(
            Vertex::simple("Idle")
                .with_entry()
                .with_exit()
                .on(Rule::on_kind(ENTER, go_with("Deep", "Taken"))),
        )
        .with(
            Vertex::composite("Outer", Target::vertex("Inner").with_effect("OuterInitial"))
                .with_entry()
                .with_exit()
                .on(Rule::on_kind(DESCEND, go_with("Deep", "Taken")))
                .on(Rule::on_kind(PING, Answer::Handled))
                .on(Rule::on_kind(LEAVE, go_with("Idle", "Taken"))),
        )
        .with(
            Vertex::composite("Inner", Target::vertex("Deep").with_effect("InnerInitial"))
                .inside("Outer")
                .with_entry()
                .with_exit()
                .on(Rule::on_kind(REPEAT, go_with("Inner", "Taken")))
                .on(Rule::on_kind(
                    LOCAL_SIBLING,
                    Answer::LocalTransition(Target::vertex("Beside").with_effect("Taken")),
                )),
        )
        .with(
            Vertex::simple("Deep")
                .inside("Inner")
                .with_entry()
                .with_exit()
                .on(Rule::on_kind(SIBLING, go_with("Beside", "Taken")))
                .on(Rule::on_kind(ASCEND, go_with("Inner", "Taken"))),
        )
        .with(
            Vertex::simple("Beside")
                .inside("Inner")
                .with_entry()
                .with_exit(),
        )
}

/// Returns the initialized machine and the trace of its initial transition.
fn initialized(description: Description) -> (Model, Vec<Call>) {
    let mut model = Model::new(description);
    let step = model.init();

    assert_eq!(step.result, Ok(()));

    (model, step.trace)
}

/// Returns the initialized hierarchy and the response and trace of `event_kind`.
fn handled(event_kind: u32) -> (Model, Response, Vec<Call>) {
    let (mut model, _) = initialized(hierarchy());
    let step = model.handle(kind(event_kind));

    (
        model,
        step.result.expect("the machine cannot fail"),
        step.trace,
    )
}

#[test]
fn init_enters_both_composite_states_and_runs_each_initial_effect_after_its_entry() {
    let (model, trace) = initialized(hierarchy());

    assert_eq!(
        trace,
        [
            effect("Start"),
            entry("Outer"),
            effect("OuterInitial"),
            entry("Inner"),
            effect("InnerInitial"),
            entry("Deep"),
        ]
    );
    assert_eq!(
        model.configuration().cloned(),
        active(&["Outer", "Inner", "Deep"])
    );
}

#[test]
fn event_that_the_leaf_leaves_unhandled_is_answered_by_the_outer_composite_state() {
    let (model, response, trace) = handled(PING);

    assert_eq!(response, Response::Consumed);
    assert_eq!(trace, [event("Deep"), event("Inner"), event("Outer")]);
    assert_eq!(
        model.configuration().cloned(),
        active(&["Outer", "Inner", "Deep"])
    );
}

#[test]
fn transition_between_siblings_exits_the_source_and_enters_the_target() {
    let (model, response, trace) = handled(SIBLING);

    assert_eq!(response, Response::Transitioned);
    assert_eq!(
        trace,
        [
            event("Deep"),
            exit("Deep"),
            effect("Taken"),
            entry("Beside")
        ]
    );
    assert_eq!(
        model.configuration().cloned(),
        active(&["Outer", "Inner", "Beside"])
    );
}

#[test]
fn external_transition_of_a_composite_state_to_itself_exits_and_enters_it_again() {
    let (model, response, trace) = handled(REPEAT);

    assert_eq!(response, Response::Transitioned);
    assert_eq!(
        trace,
        [
            event("Deep"),
            event("Inner"),
            exit("Deep"),
            exit("Inner"),
            effect("Taken"),
            entry("Inner"),
            effect("InnerInitial"),
            entry("Deep"),
        ]
    );
    assert_eq!(
        model.configuration().cloned(),
        active(&["Outer", "Inner", "Deep"])
    );
}

#[test]
fn external_transition_into_a_substate_exits_and_enters_the_source_composite_state() {
    let (model, response, trace) = handled(DESCEND);

    assert_eq!(response, Response::Transitioned);
    assert_eq!(
        trace,
        [
            event("Deep"),
            event("Inner"),
            event("Outer"),
            exit("Deep"),
            exit("Inner"),
            exit("Outer"),
            effect("Taken"),
            entry("Outer"),
            entry("Inner"),
            entry("Deep"),
        ]
    );
    assert_eq!(
        model.configuration().cloned(),
        active(&["Outer", "Inner", "Deep"])
    );
}

#[test]
fn local_transition_into_a_substate_skips_the_exit_and_entry_of_the_composite_state() {
    let (model, response, trace) = handled(LOCAL_SIBLING);

    assert_eq!(response, Response::Transitioned);
    assert_eq!(
        trace,
        [
            event("Deep"),
            event("Inner"),
            exit("Deep"),
            effect("Taken"),
            entry("Beside"),
        ]
    );
    assert_eq!(
        model.configuration().cloned(),
        active(&["Outer", "Inner", "Beside"])
    );
}

#[test]
fn transition_to_the_containing_composite_state_exits_it_and_enters_it_by_default() {
    let (model, response, trace) = handled(ASCEND);

    assert_eq!(response, Response::Transitioned);
    assert_eq!(
        trace,
        [
            event("Deep"),
            exit("Deep"),
            exit("Inner"),
            effect("Taken"),
            entry("Inner"),
            effect("InnerInitial"),
            entry("Deep"),
        ]
    );
    assert_eq!(
        model.configuration().cloned(),
        active(&["Outer", "Inner", "Deep"])
    );
}

#[test]
fn transition_through_the_top_region_exits_and_enters_every_composite_state_on_the_way() {
    let (mut model, response, trace) = handled(LEAVE);

    assert_eq!(response, Response::Transitioned);
    assert_eq!(
        trace,
        [
            event("Deep"),
            event("Inner"),
            event("Outer"),
            exit("Deep"),
            exit("Inner"),
            exit("Outer"),
            effect("Taken"),
            entry("Idle"),
        ]
    );
    assert_eq!(model.configuration().cloned(), active(&["Idle"]));

    let step = model.handle(kind(ENTER));

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        [
            event("Idle"),
            exit("Idle"),
            effect("Taken"),
            entry("Outer"),
            entry("Inner"),
            entry("Deep"),
        ]
    );
    assert_eq!(
        model.configuration().cloned(),
        active(&["Outer", "Inner", "Deep"])
    );
}

// MARK: Final states

const BEGIN: u32 = 0;
const FINISH: u32 = 1;
const PIPELINE_LEAVE: u32 = 2;

/// `Idle` and `Job` with `Working` and the final state `Done`. The completion
/// function of `Job` goes to `Idle` if `completes` is `true`.
fn pipeline(completes: bool) -> Description {
    let completion_answer = match completes {
        true => go_with("Idle", "Completed"),
        false => Answer::Unhandled,
    };

    Description::new(Target::vertex("Idle"))
        .with(
            Vertex::simple("Idle")
                .with_entry()
                .with_exit()
                .on(Rule::on_kind(BEGIN, go("Job"))),
        )
        .with(
            Vertex::composite("Job", Target::vertex("Working"))
                .with_entry()
                .with_exit()
                .with_completion([Rule::always(completion_answer)])
                .on(Rule::on_kind(PIPELINE_LEAVE, go_with("Idle", "Left"))),
        )
        .with(
            Vertex::simple("Working")
                .inside("Job")
                .with_entry()
                .with_exit()
                .on(Rule::on_kind(FINISH, go("Done"))),
        )
        .with(Vertex::final_state("Done").inside("Job"))
}

/// Returns the pipeline after `Begin`: it is in `Working`.
fn working(completes: bool) -> Model {
    let (mut model, init) = initialized(pipeline(completes));

    assert_eq!(init, [entry("Idle")]);

    let step = model.handle(kind(BEGIN));

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        [event("Idle"), exit("Idle"), entry("Job"), entry("Working")]
    );

    model
}

#[test]
fn reaching_the_final_state_takes_the_completion_transition_of_the_composite_state_at_once() {
    let mut model = working(true);

    let step = model.handle(kind(FINISH));

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        [
            event("Working"),
            exit("Working"),
            completion("Job"),
            exit("Job"),
            effect("Completed"),
            entry("Idle"),
        ]
    );
    assert_eq!(model.configuration().cloned(), active(&["Idle"]));
}

#[test]
fn composite_state_that_declines_to_complete_stays_in_its_final_state() {
    let mut model = working(false);

    let step = model.handle(kind(FINISH));

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        [event("Working"), exit("Working"), completion("Job")]
    );
    assert_eq!(model.configuration().cloned(), active(&["Job", "Done"]));
}

#[test]
fn final_state_leaves_each_event_to_its_composite_state_and_runs_no_exit_for_itself() {
    let mut model = working(false);

    assert_eq!(
        model.handle(kind(FINISH)).result,
        Ok(Response::Transitioned)
    );

    let step = model.handle(kind(PIPELINE_LEAVE));

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        [event("Job"), exit("Job"), effect("Left"), entry("Idle")]
    );
    assert_eq!(model.configuration().cloned(), active(&["Idle"]));
}

#[test]
fn reaching_a_final_state_in_the_top_region_completes_the_machine_without_its_exit_behavior() {
    let description = Description::new(Target::vertex("Idle"))
        .with(
            Vertex::simple("Idle")
                .with_exit()
                .on(Rule::on_kind(BEGIN, go("Over"))),
        )
        .with(Vertex::final_state("Over"));
    let (mut model, _) = initialized(description);

    let step = model.handle(kind(BEGIN));

    assert_eq!(step.result, Ok(Response::Terminated));
    assert_eq!(step.trace, [event("Idle"), exit("Idle")]);
    assert_eq!(model.termination(), Some(Termination::Completed));
    assert_eq!(model.configuration(), None);
    assert!(!model.is_poisoned());
}

// MARK: Exit points

const FINISHED: u32 = 0;
const ABORTED: u32 = 1;

fn worker() -> Description {
    let leave = |exit_point: &'static str| {
        Answer::Transition(Target::exit(exit_point).with_effect("Taken"))
    };

    Description::new(Target::vertex("Job"))
        .with(
            Vertex::composite("Job", Target::vertex("Working"))
                .with_entry()
                .with_exit(),
        )
        .with(
            Vertex::simple("Working")
                .inside("Job")
                .with_entry()
                .with_exit()
                .on(Rule::on_kind(FINISHED, leave("Finished")))
                .on(Rule::on_kind(ABORTED, leave("Aborted"))),
        )
}

#[test]
fn transition_to_an_exit_point_runs_every_exit_behavior_then_the_effect_and_stores_the_exit_point()
{
    let (mut model, init) = initialized(worker());

    assert_eq!(init, [entry("Job"), entry("Working")]);

    let step = model.handle(kind(FINISHED));

    assert_eq!(step.result, Ok(Response::Terminated));
    assert_eq!(
        step.trace,
        [
            event("Working"),
            exit("Working"),
            exit("Job"),
            effect("Taken")
        ]
    );
    assert_eq!(model.termination(), Some(Termination::Exited("Finished")));
    assert_eq!(model.configuration(), None);
    assert!(!model.is_poisoned());
}

#[test]
fn each_exit_point_value_is_stored_as_given() {
    let (mut model, _) = initialized(worker());

    let step = model.handle(kind(ABORTED));

    assert_eq!(step.result, Ok(Response::Terminated));
    assert_eq!(model.termination(), Some(Termination::Exited("Aborted")));
}
