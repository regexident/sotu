//! Tests of the history of a generated parent whose submachine state leaves
//! through an exit point.
//!
//! The scenarios run in each combination of modes, with the same steps and the
//! same expected traces.

use sotu::Response;

use super::gate;
use super::pier::{Input, Pier, State};
use super::rig::{StateMachine, init_pier, run_pier, send_pier};
use crate::signal::{Berthing, Branch, Go};

/// Returns a pier that the order `berthing` moved into its submachine state,
/// and that the event `event` moved out of it, with the trace of the step that
/// left.
fn left_through(berthing: Berthing, event: Input) -> (StateMachine<Pier>, Vec<&'static str>) {
    let (mut machine, _) = init_pier(Pier::default());

    run_pier(&mut machine, Input::Berthing(berthing));

    let (result, trace) = send_pier(&mut machine, event);

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    assert_eq!(machine.state(), Some(&State::Landing));

    (machine, trace)
}

// uml[verify sm.pseudo.shallow-history-restores]
// sotu[verify history.record]
#[test]
fn a_shallow_history_restores_the_submachine_state_that_a_direct_exit_left() {
    let (mut machine, trace) = left_through(Berthing::Dock, Input::Go(Go));

    // The exit of the gate leaves `Quay`, so the history of `Quay` records
    // `Dock`.
    assert_eq!(
        trace,
        [
            "open.event",
            "open.exit",
            "gate.go",
            "dock.exit",
            "quay.exit",
            "pier.land",
        ]
    );
    assert_eq!(machine.dock.state(), None);

    let trace = run_pier(&mut machine, Input::Berthing(Berthing::Quay));

    // The history target enters `Dock`, and the gate enters by default. `Berth`
    // is the initial state of `Quay` and does not run.
    assert_eq!(
        trace,
        [
            "landing.event",
            "to_quay",
            "quay.entry",
            "dock.entry",
            "open.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Dock));
    assert_eq!(machine.dock.state(), Some(&gate::State::Open));
}

// uml[verify sm.pseudo.shallow-history-restores]
// sotu[verify history.record]
#[test]
fn a_shallow_history_restores_the_submachine_state_that_an_exit_after_a_choice_left() {
    let (mut machine, trace) = left_through(Berthing::Dock, Input::Branch(Branch));

    // The choice of the gate returns the exit point. The leaf of the pier is
    // `Dock` for the whole step, so the history of `Quay` records it.
    assert_eq!(
        trace,
        [
            "open.event",
            "open.exit",
            "gate.choice",
            "gate.picked",
            "dock.exit",
            "quay.exit",
            "pier.land",
        ]
    );
    assert_eq!(machine.dock.state(), None);

    let trace = run_pier(&mut machine, Input::Berthing(Berthing::Quay));

    assert_eq!(
        trace,
        [
            "landing.event",
            "to_quay",
            "quay.entry",
            "dock.entry",
            "open.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Dock));
    assert_eq!(machine.dock.state(), Some(&gate::State::Open));
}

// uml[verify sm.pseudo.deep-history-restores]
// sotu[verify history.record]
#[test]
fn a_deep_history_restores_the_submachine_state_that_a_direct_exit_left() {
    let (mut machine, trace) = left_through(Berthing::Slip, Input::Go(Go));

    assert_eq!(
        trace,
        [
            "open.event",
            "open.exit",
            "gate.go",
            "slip.exit",
            "jetty.exit",
            "mole.exit",
            "pier.land",
        ]
    );
    assert_eq!(machine.slip.state(), None);

    let trace = run_pier(&mut machine, Input::Berthing(Berthing::Mole));

    // The deep history enters `Jetty` and `Slip`, and it skips the initial
    // transitions of `Mole` and `Jetty`.
    assert_eq!(
        trace,
        [
            "landing.event",
            "to_mole",
            "mole.entry",
            "jetty.entry",
            "slip.entry",
            "open.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Slip));
    assert_eq!(machine.slip.state(), Some(&gate::State::Open));
}

// uml[verify sm.pseudo.deep-history-restores]
// sotu[verify history.record]
#[test]
fn a_deep_history_restores_the_submachine_state_that_an_exit_after_a_choice_left() {
    let (mut machine, trace) = left_through(Berthing::Slip, Input::Branch(Branch));

    assert_eq!(
        trace,
        [
            "open.event",
            "open.exit",
            "gate.choice",
            "gate.picked",
            "slip.exit",
            "jetty.exit",
            "mole.exit",
            "pier.land",
        ]
    );
    assert_eq!(machine.slip.state(), None);

    let trace = run_pier(&mut machine, Input::Berthing(Berthing::Mole));

    assert_eq!(
        trace,
        [
            "landing.event",
            "to_mole",
            "mole.entry",
            "jetty.entry",
            "slip.entry",
            "open.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Slip));
    assert_eq!(machine.slip.state(), Some(&gate::State::Open));
}
