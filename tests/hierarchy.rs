//! Tests of the machines that `#[state_machine]` generates with composite
//! states.
//!
//! The crate denies warnings, missing documentation and the default lints of
//! clippy, because a user crate can deny the same lints.

#![cfg(feature = "macros")]
#![deny(warnings, missing_docs, clippy::all)]

use sotu::blocking::StateMachine;
use sotu::prelude::*;
use sotu::{CompositeNode, StateNode};

/// The calls of the behaviors, in order.
type Trace = Vec<&'static str>;

/// The events of the machine. Each event is answered by one state, and the
/// states between it and the active leaf leave it unhandled.
enum Input {
    /// Answered by `Deep`: a transition to its sibling `Beside`.
    Sibling,
    /// Answered by `Deep`: a transition to the composite state `Inner`.
    Ascend,
    /// Answered by `Inner`: a transition to itself.
    Repeat,
    /// Answered by `Inner`: a local transition to `Beside`.
    LocalSibling,
    /// Answered by `Inner`: a deferral.
    Hold,
    /// Answered by `Outer`: a transition to `Deep`, which it contains.
    Descend,
    /// Answered by `Outer`: an internal transition.
    Ping,
    /// Answered by `Outer`: a transition to `Idle` in the top region.
    Leave,
    /// Answered by `Idle`: a transition to `Deep`.
    Enter,
}

/// The effects of the transitions.
enum Effect {
    Start,
    OuterInitial,
    InnerInitial,
    Taken,
}

/// The hierarchy of the machine:
///
/// ```plain
/// Idle
/// Outer
///   Inner
///     Deep
///     Beside
/// ```
struct Hierarchy;

#[state_machine(
    initial = Target::from(CompositeState::Outer).with(Effect::Start),
    event = Input,
    context = trace: Trace,
    effect = Effect,
)]
impl Hierarchy {
    #[state(entry = enter_idle, exit = leave_idle)]
    fn idle(event: &Input, trace: &mut Trace) -> Outcome<Self> {
        trace.push("event idle");

        match event {
            Input::Enter => Transition(Target::from(State::Deep).with(Effect::Taken)),
            _ => Unhandled,
        }
    }

    #[composite_state(
        initial = Target::from(CompositeState::Inner).with(Effect::OuterInitial),
        entry = enter_outer,
        exit = leave_outer,
    )]
    fn outer(event: &Input, trace: &mut Trace) -> Outcome<Self> {
        trace.push("event outer");

        match event {
            Input::Descend => Transition(Target::from(State::Deep).with(Effect::Taken)),
            Input::Ping => Handled,
            Input::Leave => Transition(Target::from(State::Idle).with(Effect::Taken)),
            _ => Unhandled,
        }
    }

    #[composite_state(
        parent = outer,
        initial = Target::from(State::Deep).with(Effect::InnerInitial),
        entry = enter_inner,
        exit = leave_inner,
    )]
    fn inner(event: &Input, trace: &mut Trace) -> Outcome<Self> {
        trace.push("event inner");

        match event {
            Input::Repeat => Transition(Target::from(CompositeState::Inner).with(Effect::Taken)),
            Input::LocalSibling => LocalTransition(Target::from(State::Beside).with(Effect::Taken)),
            Input::Hold => Defer,
            _ => Unhandled,
        }
    }

    #[state(parent = inner, entry = enter_deep, exit = leave_deep)]
    fn deep(event: &Input, trace: &mut Trace) -> Outcome<Self> {
        trace.push("event deep");

        match event {
            Input::Sibling => Transition(Target::from(State::Beside).with(Effect::Taken)),
            Input::Ascend => Transition(Target::from(CompositeState::Inner).with(Effect::Taken)),
            _ => Unhandled,
        }
    }

    #[state(parent = inner, entry = enter_beside, exit = leave_beside)]
    fn beside(trace: &mut Trace) -> Outcome<Self> {
        trace.push("event beside");

        Unhandled
    }

    fn enter_idle(trace: &mut Trace) {
        trace.push("entry idle");
    }

    fn leave_idle(trace: &mut Trace) {
        trace.push("exit idle");
    }

    fn enter_outer(trace: &mut Trace) {
        trace.push("entry outer");
    }

    fn leave_outer(trace: &mut Trace) {
        trace.push("exit outer");
    }

    fn enter_inner(trace: &mut Trace) {
        trace.push("entry inner");
    }

    fn leave_inner(trace: &mut Trace) {
        trace.push("exit inner");
    }

    fn enter_deep(trace: &mut Trace) {
        trace.push("entry deep");
    }

    fn leave_deep(trace: &mut Trace) {
        trace.push("exit deep");
    }

    fn enter_beside(trace: &mut Trace) {
        trace.push("entry beside");
    }

    fn leave_beside(trace: &mut Trace) {
        trace.push("exit beside");
    }

    #[effect]
    fn apply(effect: Effect, trace: &mut Trace) {
        trace.push(match effect {
            Effect::Start => "effect start",
            Effect::OuterInitial => "effect outer initial",
            Effect::InnerInitial => "effect inner initial",
            Effect::Taken => "effect taken",
        });
    }
}

/// Initializes the machine and returns it with the calls of the initial
/// transition.
fn initialized() -> (StateMachine<Hierarchy>, Trace) {
    let mut trace = Trace::new();
    let machine = Hierarchy.state_machine().init(&mut trace);

    (machine, trace)
}

/// Initializes the machine and returns it with an empty trace, so that the
/// trace of a test starts with its first event.
fn started() -> (StateMachine<Hierarchy>, Trace) {
    let (machine, mut trace) = initialized();

    trace.clear();

    (machine, trace)
}

// MARK: Initialization

// uml[verify sm.pseudo.initial-transition-limits]
#[test]
fn init_enters_both_composite_states_and_runs_each_initial_effect_after_its_entry() {
    let (machine, trace) = initialized();

    assert_eq!(
        trace,
        [
            "effect start",
            "entry outer",
            "effect outer initial",
            "entry inner",
            "effect inner initial",
            "entry deep",
        ]
    );
    assert!(matches!(machine.state(), Some(State::Deep)));
}

// MARK: Selection

#[test]
fn event_that_the_leaf_leaves_unhandled_is_answered_by_the_outer_composite_state() {
    let (mut machine, mut trace) = started();

    let response = machine.handle(Input::Ping, &mut trace);

    assert!(matches!(response, Ok(Response::Consumed)));
    assert_eq!(trace, ["event deep", "event inner", "event outer"]);
    assert!(matches!(machine.state(), Some(State::Deep)));
}

#[test]
fn deferral_by_a_composite_state_returns_the_event_and_keeps_the_configuration() {
    let (mut machine, mut trace) = started();

    let response = machine.handle(Input::Hold, &mut trace);

    assert!(matches!(response, Ok(Response::Deferred(Input::Hold))));
    assert_eq!(trace, ["event deep", "event inner"]);
    assert!(matches!(machine.state(), Some(State::Deep)));
}

// MARK: The boundary table

#[test]
fn transition_between_siblings_exits_the_source_and_enters_the_target() {
    let (mut machine, mut trace) = started();

    let response = machine.handle(Input::Sibling, &mut trace);

    assert!(matches!(response, Ok(Response::Transitioned)));
    assert_eq!(
        trace,
        ["event deep", "exit deep", "effect taken", "entry beside"]
    );
    assert!(matches!(machine.state(), Some(State::Beside)));
}

#[test]
fn external_transition_of_a_composite_state_to_itself_exits_and_enters_it_again() {
    let (mut machine, mut trace) = started();

    let response = machine.handle(Input::Repeat, &mut trace);

    assert!(matches!(response, Ok(Response::Transitioned)));
    assert_eq!(
        trace,
        [
            "event deep",
            "event inner",
            "exit deep",
            "exit inner",
            "effect taken",
            "entry inner",
            "effect inner initial",
            "entry deep",
        ]
    );
    assert!(matches!(machine.state(), Some(State::Deep)));
}

#[test]
fn external_transition_into_a_substate_exits_and_enters_the_source_composite_state() {
    let (mut machine, mut trace) = started();

    let response = machine.handle(Input::Descend, &mut trace);

    assert!(matches!(response, Ok(Response::Transitioned)));
    assert_eq!(
        trace,
        [
            "event deep",
            "event inner",
            "event outer",
            "exit deep",
            "exit inner",
            "exit outer",
            "effect taken",
            "entry outer",
            "entry inner",
            "entry deep",
        ]
    );
    assert!(matches!(machine.state(), Some(State::Deep)));
}

#[test]
fn local_transition_into_a_substate_skips_the_exit_and_entry_of_the_composite_state() {
    let (mut machine, mut trace) = started();

    let response = machine.handle(Input::LocalSibling, &mut trace);

    assert!(matches!(response, Ok(Response::Transitioned)));
    assert_eq!(
        trace,
        [
            "event deep",
            "event inner",
            "exit deep",
            "effect taken",
            "entry beside",
        ]
    );
    assert!(matches!(machine.state(), Some(State::Beside)));
}

#[test]
fn transition_to_the_containing_composite_state_exits_it_and_enters_it_by_default() {
    let (mut machine, mut trace) = started();

    let response = machine.handle(Input::Ascend, &mut trace);

    assert!(matches!(response, Ok(Response::Transitioned)));
    assert_eq!(
        trace,
        [
            "event deep",
            "exit deep",
            "exit inner",
            "effect taken",
            "entry inner",
            "effect inner initial",
            "entry deep",
        ]
    );
    assert!(matches!(machine.state(), Some(State::Deep)));
}

#[test]
fn transition_through_the_top_region_exits_and_enters_every_composite_state_on_the_way() {
    let (mut machine, mut trace) = started();

    let left = machine.handle(Input::Leave, &mut trace);

    assert!(matches!(left, Ok(Response::Transitioned)));
    assert_eq!(
        trace,
        [
            "event deep",
            "event inner",
            "event outer",
            "exit deep",
            "exit inner",
            "exit outer",
            "effect taken",
            "entry idle",
        ]
    );
    assert!(matches!(machine.state(), Some(State::Idle)));

    trace.clear();

    let entered = machine.handle(Input::Enter, &mut trace);

    assert!(matches!(entered, Ok(Response::Transitioned)));
    assert_eq!(
        trace,
        [
            "event idle",
            "exit idle",
            "effect taken",
            "entry outer",
            "entry inner",
            "entry deep",
        ]
    );
    assert!(matches!(machine.state(), Some(State::Deep)));
}

// MARK: Structure

#[test]
fn nodes_report_the_composite_state_that_contains_them() {
    assert_eq!(
        [
            State::Idle.parent(),
            State::Deep.parent(),
            State::Beside.parent(),
        ],
        [
            None,
            Some(CompositeState::Inner),
            Some(CompositeState::Inner)
        ]
    );
    assert_eq!(
        [
            CompositeNode::<Hierarchy>::parent(CompositeState::Outer),
            CompositeNode::<Hierarchy>::parent(CompositeState::Inner),
        ],
        [None, Some(CompositeState::Outer)]
    );
}
