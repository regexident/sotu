//! Tests of the history targets.
//!
//! Each test asserts the complete trace of calls. A history target enters its
//! composite state, and the trace shows what the engine restores after that.
//!
//! The scenario [`Kinds`] starts in `Idle` and gives every composite state the
//! same history kind. The tests move the machine to the leaf that they need, so
//! the same scenario serves each leaf. The other history files of this
//! directory use the helpers of this file.

use std::vec;
use std::vec::Vec;

use super::{StateMachine, init, started};
use crate::machine::{
    Answer, Call, Composite, Destination, Effect, Event, Node, Rig, RigError, Scenario, State,
    ToHistory, ToIdle,
};
use sotu::{HistoryKind, Never, Response, Target};

pub(super) const IDLE: Node = Node::State(State::Idle);

/// The answer of `from` to an event that moves the machine to `destination`
/// without an effect.
pub(super) const fn go(from: Node, destination: Destination) -> [(Node, Answer); 1] {
    [(from, Answer::Transition(destination, None))]
}

/// The event that `Idle` answers with a transition to the history of
/// `composite`, with the effect `Taken`.
pub(super) const fn history_of(composite: Composite) -> [(Node, Answer); 1] {
    [(
        IDLE,
        Answer::Transition(Destination::History(composite), Some(Effect::Taken)),
    )]
}

/// The event that `from` answers with a transition to `Idle`.
pub(super) const fn leave(from: Node) -> [(Node, Answer); 1] {
    go(from, Destination::State(State::Idle))
}

/// A scenario with the initial leaf `Idle` and one history kind for all
/// composite states.
///
/// `DEEP` selects deep history, and shallow history otherwise. With `DEFAULT`,
/// `Outer` has the default history target `Shallow` and `Side` has the default
/// history target `Aux`. Each of them carries the effect `Chosen`, so a trace
/// shows when the default history target runs.
pub(super) struct Kinds<const DEEP: bool, const DEFAULT: bool>;

pub(super) type ShallowHistory = Kinds<false, false>;
pub(super) type DeepHistory = Kinds<true, false>;
pub(super) type ShallowWithDefault = Kinds<false, true>;
pub(super) type DeepWithDefault = Kinds<true, true>;

impl<const DEEP: bool, const DEFAULT: bool> Scenario for Kinds<DEEP, DEFAULT> {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::state(State::Idle)
    }

    fn history(_composite: Composite) -> Option<HistoryKind> {
        match DEEP {
            true => Some(HistoryKind::Deep),
            false => Some(HistoryKind::Shallow),
        }
    }

    fn history_default<E: RigError>(composite: Composite) -> Option<Target<Rig<Self, E>>> {
        match (DEFAULT, composite) {
            (true, Composite::Outer) => Some(Target::state(State::Shallow).with(Effect::Chosen)),
            (true, Composite::Side) => Some(Target::state(State::Aux).with(Effect::Chosen)),
            _ => None,
        }
    }
}

/// Handles `event` and asserts that it caused a transition. The trace of the
/// step stays in `trace`.
pub(super) fn moved<S: Scenario>(
    machine: &mut StateMachine<Rig<S, Never>>,
    event: impl Into<Event>,
    trace: &mut Vec<Call>,
) {
    let response = machine.handle(event, trace);

    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
}

/// Starts a machine in `Idle` and moves it to `state` with an event that
/// `Idle` answers. The trace is empty afterwards.
pub(super) fn started_at<S: Scenario>(state: State) -> (StateMachine<Rig<S, Never>>, Vec<Call>) {
    let (mut machine, mut trace) = started::<S>();

    moved(
        &mut machine,
        go(IDLE, Destination::State(state)),
        &mut trace,
    );

    assert_eq!(machine.state(), Some(&state));
    trace.clear();

    (machine, trace)
}

// MARK: Never active

// uml[verify sm.pseudo.default-entry-fallback]
// sotu[verify am.default-history]
#[test]
fn initial_history_target_of_a_composite_state_that_never_exited_runs_its_initial_transition() {
    let (machine, trace) = init::<ToHistory>();

    assert_eq!(
        trace,
        vec![
            Call::Effect(Effect::Start),
            Call::CompositeEntry(Composite::Outer),
            Call::Effect(Effect::OuterInitial),
            Call::CompositeEntry(Composite::Inner),
            Call::Effect(Effect::InnerInitial),
            Call::StateEntry(State::Deep),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Deep));
}

// uml[verify sm.pseudo.default-entry-fallback]
// sotu[verify am.default-history]
#[test]
fn history_target_of_a_composite_state_that_never_exited_runs_its_initial_transition() {
    let (mut machine, mut trace) = started::<ToIdle>();

    let response = machine.handle(history_of(Composite::Outer), &mut trace);

    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Idle),
            Call::StateExit(State::Idle),
            Call::Effect(Effect::Taken),
            Call::CompositeEntry(Composite::Outer),
            Call::Effect(Effect::OuterInitial),
            Call::CompositeEntry(Composite::Inner),
            Call::Effect(Effect::InnerInitial),
            Call::StateEntry(State::Deep),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Deep));
}

// uml[verify sm.pseudo.default-history-transition]
// uml[verify sm.pseudo.default-shallow-history]
// uml[verify sm.entry.shallow-history-entry]
// sotu[verify am.default-history]
#[test]
fn shallow_history_target_that_never_exited_enters_the_default_history_target() {
    let (mut machine, mut trace) = started::<ShallowWithDefault>();

    let response = machine.handle(history_of(Composite::Outer), &mut trace);

    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Idle),
            Call::StateExit(State::Idle),
            Call::Effect(Effect::Taken),
            Call::CompositeEntry(Composite::Outer),
            Call::Effect(Effect::Chosen),
            Call::StateEntry(State::Shallow),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Shallow));
}

// uml[verify sm.pseudo.default-history-transition]
// uml[verify sm.entry.deep-history-entry]
// sotu[verify am.default-history]
#[test]
fn deep_history_target_that_never_exited_enters_the_default_history_target() {
    let (mut machine, mut trace) = started::<DeepWithDefault>();

    let response = machine.handle(history_of(Composite::Outer), &mut trace);

    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Idle),
            Call::StateExit(State::Idle),
            Call::Effect(Effect::Taken),
            Call::CompositeEntry(Composite::Outer),
            Call::Effect(Effect::Chosen),
            Call::StateEntry(State::Shallow),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Shallow));
}
