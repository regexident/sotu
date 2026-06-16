//! Tests of the machines that `#[state_machine]` generates with final states.
//!
//! The crate denies warnings, missing documentation and the default lints of
//! clippy, because a user crate can deny the same lints. In particular, the
//! function of a final state is never called, and the crate must still compile
//! without a warning about unused code.

#![cfg(feature = "macros")]
#![deny(warnings, missing_docs, clippy::all)]

use sotu::prelude::*;
use sotu::{CompositeNode, StateKind, StateNode};

/// The calls of the behaviors, in order, and the answer of the completion
/// function of the composite state.
#[derive(Default)]
pub struct Log {
    calls: Vec<&'static str>,
    completes: bool,
}

/// The events of the machines.
pub enum Input {
    /// Answered by `Idle`: a transition to the composite state `Job`.
    Begin,
    /// Answered by `Working`: a transition to its sibling, the final state
    /// `Done`.
    Finish,
    /// Answered by `Job`: a transition to `Idle`.
    Leave,
    /// Answered by `Idle`: a transition to the final state `Over` in the top
    /// region.
    End,
}

/// The effects of the transitions.
pub enum Effect {
    /// The transition that the completion function of `Job` takes.
    Completed,
    /// The transition that the handler of `Job` takes.
    Left,
}

/// A machine whose composite state `Job` contains the final state `Done`.
///
/// ```plain
/// Idle
/// Job
///   Working
///   Done (final)
/// ```
mod nested {
    use super::*;

    pub struct Pipeline;

    #[state_machine(
        initial = State::Idle,
        event = Input,
        context = log: Log,
        effect = Effect,
    )]
    impl Pipeline {
        #[state(entry = enter_idle, exit = leave_idle)]
        fn idle(event: &Input, log: &mut Log) -> Outcome<Self> {
            log.calls.push("event idle");

            match event {
                Input::Begin => Transition(Target::from(CompositeState::Job)),
                _ => Unhandled,
            }
        }

        #[composite_state(
            initial = State::Working,
            entry = enter_job,
            exit = leave_job,
            completion = complete_job,
        )]
        fn job(event: &Input, log: &mut Log) -> Outcome<Self> {
            log.calls.push("event job");

            match event {
                Input::Leave => Transition(Target::from(State::Idle).with(Effect::Left)),
                _ => Unhandled,
            }
        }

        #[state(parent = job, entry = enter_working, exit = leave_working)]
        fn working(event: &Input, log: &mut Log) -> Outcome<Self> {
            log.calls.push("event working");

            match event {
                Input::Finish => Transition(Target::from(State::Done)),
                _ => Unhandled,
            }
        }

        #[final_state(parent = job)]
        fn done() {}

        fn enter_idle(log: &mut Log) {
            log.calls.push("entry idle");
        }

        fn leave_idle(log: &mut Log) {
            log.calls.push("exit idle");
        }

        fn enter_job(log: &mut Log) {
            log.calls.push("entry job");
        }

        fn leave_job(log: &mut Log) {
            log.calls.push("exit job");
        }

        fn complete_job(log: &mut Log) -> Outcome<Self> {
            log.calls.push("completion job");

            if log.completes {
                Transition(Target::from(State::Idle).with(Effect::Completed))
            } else {
                Unhandled
            }
        }

        fn enter_working(log: &mut Log) {
            log.calls.push("entry working");
        }

        fn leave_working(log: &mut Log) {
            log.calls.push("exit working");
        }

        #[effect]
        fn apply(effect: Effect, log: &mut Log) {
            log.calls.push(match effect {
                Effect::Completed => "effect completed",
                Effect::Left => "effect left",
            });
        }
    }
}

/// A machine whose top region contains the final state `Over`.
mod top {
    use super::*;

    pub struct Lifetime;

    #[state_machine(initial = State::Idle, event = Input, context = log: Log)]
    impl Lifetime {
        #[state(exit = leave_idle)]
        fn idle(event: &Input, log: &mut Log) -> Outcome<Self> {
            log.calls.push("event idle");

            match event {
                Input::End => Transition(Target::from(State::Over)),
                _ => Unhandled,
            }
        }

        #[final_state]
        fn over() {}

        fn leave_idle(log: &mut Log) {
            log.calls.push("exit idle");
        }
    }
}

/// Starts a machine in `Job` with an empty log.
fn started_job(completes: bool) -> (sotu::blocking::StateMachine<nested::Pipeline>, Log) {
    let mut log = Log {
        completes,
        ..Log::default()
    };
    let mut machine = nested::Pipeline.state_machine().init(&mut log);

    let response = machine.handle(Input::Begin, &mut log);

    assert!(matches!(response, Ok(Response::Transitioned)));
    assert_eq!(
        log.calls,
        [
            "entry idle",
            "event idle",
            "exit idle",
            "entry job",
            "entry working",
        ]
    );

    log.calls.clear();

    (machine, log)
}

// MARK: Final state in a composite state

// sotu[verify am.final-state]
#[test]
fn reaching_the_final_state_takes_the_completion_transition_of_the_composite_state_at_once() {
    let (mut machine, mut log) = started_job(true);

    let response = machine.handle(Input::Finish, &mut log);

    assert!(matches!(response, Ok(Response::Transitioned)));
    assert_eq!(
        log.calls,
        [
            "event working",
            "exit working",
            "completion job",
            "exit job",
            "effect completed",
            "entry idle",
        ]
    );
    assert!(matches!(machine.state(), Some(nested::State::Idle)));
}

// sotu[verify am.final-state]
#[test]
fn composite_state_that_declines_to_complete_stays_in_its_final_state() {
    let (mut machine, mut log) = started_job(false);

    let response = machine.handle(Input::Finish, &mut log);

    assert!(matches!(response, Ok(Response::Transitioned)));
    assert_eq!(
        log.calls,
        ["event working", "exit working", "completion job"]
    );
    assert!(matches!(machine.state(), Some(nested::State::Done)));
}

#[test]
fn final_state_leaves_each_event_to_its_composite_state_and_runs_no_exit_for_itself() {
    let (mut machine, mut log) = started_job(false);

    let finished = machine.handle(Input::Finish, &mut log);

    assert!(matches!(finished, Ok(Response::Transitioned)));

    log.calls.clear();

    let response = machine.handle(Input::Leave, &mut log);

    assert!(matches!(response, Ok(Response::Transitioned)));
    assert_eq!(
        log.calls,
        ["event job", "exit job", "effect left", "entry idle"]
    );
    assert!(matches!(machine.state(), Some(nested::State::Idle)));
}

// MARK: Final state in the top region

#[test]
fn reaching_a_final_state_in_the_top_region_completes_the_machine_without_its_exit_behavior() {
    let mut log = Log::default();
    let mut machine = top::Lifetime.state_machine().init(&mut log);

    let response = machine.handle(Input::End, &mut log);

    assert!(matches!(response, Ok(Response::Terminated)));
    assert_eq!(log.calls, ["event idle", "exit idle"]);
    assert!(matches!(
        machine.termination(),
        Some(Termination::Completed)
    ));
    assert!(machine.state().is_none());
    assert!(!machine.is_poisoned());
}

// MARK: Structure

#[test]
fn final_state_reports_the_kind_final_and_its_parent_and_the_others_the_kind_simple() {
    assert_eq!(
        [
            nested::State::Idle.kind(),
            nested::State::Working.kind(),
            nested::State::Done.kind(),
        ],
        [StateKind::Simple, StateKind::Simple, StateKind::Final]
    );
    assert_eq!(
        [
            nested::State::Idle.parent(),
            nested::State::Working.parent(),
            nested::State::Done.parent(),
        ],
        [
            None,
            Some(nested::CompositeState::Job),
            Some(nested::CompositeState::Job)
        ]
    );
    assert_eq!(top::State::Over.kind(), StateKind::Final);
    assert_eq!(top::State::Idle.kind(), StateKind::Simple);
    assert_eq!(
        CompositeNode::<nested::Pipeline>::parent(nested::CompositeState::Job),
        None
    );
}
