//! Tests of the machines that `#[state_machine]` generates with the key
//! `exit_point`.
//!
//! The crate denies warnings, missing documentation and the default lints of
//! clippy, because a user crate can deny the same lints.

#![cfg(feature = "macros")]
#![deny(warnings, missing_docs, clippy::all)]

use sotu::prelude::*;

/// The calls of the behaviors, in order.
type Trace = Vec<&'static str>;

/// The events of the machine.
pub enum Input {
    /// Answered by `Working`: a transition to the exit point `Finished`.
    Finish,
    /// Answered by `Working`: a transition to the exit point `Aborted`.
    Abort,
}

/// The effects of the transitions.
pub enum Effect {
    /// The effect that every transition to an exit point carries.
    Taken,
}

/// The ways in which the machine can end through an exit point.
pub enum Exit {
    /// The machine did its work.
    Finished,
    /// The machine stopped before it did its work.
    Aborted,
}

/// The hierarchy of the machine:
///
/// ```plain
/// Job
///   Working
/// ```
pub struct Worker;

#[state_machine(
    initial = CompositeState::Job,
    event = Input,
    context = trace: Trace,
    effect = Effect,
    exit_point = Exit,
)]
impl Worker {
    #[composite_state(initial = State::Working, entry = enter_job, exit = leave_job)]
    fn job() -> Outcome<Self> {
        Unhandled
    }

    #[state(parent = job, entry = enter_working, exit = leave_working)]
    fn working(event: &Input, trace: &mut Trace) -> Outcome<Self> {
        trace.push("event working");

        match event {
            Input::Finish => Transition(Target::exit(Exit::Finished).with(Effect::Taken)),
            Input::Abort => Transition(Target::exit(Exit::Aborted).with(Effect::Taken)),
        }
    }

    fn enter_job(trace: &mut Trace) {
        trace.push("entry job");
    }

    fn leave_job(trace: &mut Trace) {
        trace.push("exit job");
    }

    fn enter_working(trace: &mut Trace) {
        trace.push("entry working");
    }

    fn leave_working(trace: &mut Trace) {
        trace.push("exit working");
    }

    #[effect]
    fn apply(effect: Effect, trace: &mut Trace) {
        trace.push(match effect {
            Effect::Taken => "effect taken",
        });
    }
}

// sotu[verify root.exit-point]
#[test]
fn transition_to_an_exit_point_runs_every_exit_behavior_then_the_effect_and_stores_the_exit_point()
{
    let mut trace = Trace::new();
    let mut machine = Worker.state_machine().init(&mut trace);

    assert_eq!(trace, ["entry job", "entry working"]);

    trace.clear();

    let response = machine.handle(Input::Finish, &mut trace);

    assert!(matches!(response, Ok(Response::Terminated)));
    assert_eq!(
        trace,
        ["event working", "exit working", "exit job", "effect taken"]
    );
    assert!(matches!(
        machine.termination(),
        Some(Termination::Exited(Exit::Finished))
    ));
    assert!(machine.state().is_none());
    assert!(!machine.is_poisoned());
}

#[test]
fn each_exit_point_value_is_stored_as_given() {
    let mut trace = Trace::new();
    let mut machine = Worker.state_machine().init(&mut trace);

    let response = machine.handle(Input::Abort, &mut trace);

    assert!(matches!(response, Ok(Response::Terminated)));
    assert!(matches!(
        machine.termination(),
        Some(Termination::Exited(Exit::Aborted))
    ));
}
