//! Tests of the history of a generated parent whose submachine state leaves
//! through an exit point.
//!
//! The scenarios run in each combination of modes, with the same steps and the
//! same expected traces.

use sotu::Response;

use super::gate;
use super::pier::{Input, Pier, State};
use super::rig::{init, run, send};
use crate::signal::{Berthing, Go};

// uml[verify sm.pseudo.deep-history-restores]
// sotu[verify history.record]
#[test]
fn a_deep_history_restores_the_submachine_state_that_a_direct_exit_left() {
    let (mut machine, _) = init(Pier::default());

    run(&mut machine, Input::Berthing(Berthing::Slip));
    let (result, trace) = send(&mut machine, Input::Go(Go));

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    assert_eq!(machine.state(), Some(&State::Landing));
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

    let trace = run(&mut machine, Input::Berthing(Berthing::Mole));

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
