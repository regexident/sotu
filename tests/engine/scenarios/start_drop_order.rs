//! Tests of the order in which the wrapper drops the active chain of a machine
//! when it starts the machine again, and of what stays of the chain when the
//! machine leaves through an exit point.
//!
//! The machine of these tests is the `Level` of [`crate::machine::chain`]. A
//! leaf of a level holds a probe that writes its name to a log when it drops,
//! and the field of a level holds the child of its submachine state. Each test
//! builds a chain, starts the machine, and compares the complete log, which has
//! the names of the probes in the order of the drops. The tests call `init` and
//! `reset`, which run `try_init` and `try_reset`.

use sotu::{Response, Termination};

use super::Uninitialized;
use crate::machine::chain::{ChainExit, Leaf, Level, Log, Probe, nested};

// sotu[verify submachine.record]
#[test]
fn an_exit_point_of_the_root_in_a_submachine_state_keeps_the_record_of_its_field() {
    let log = Log::default();
    let level = Level {
        leaves: true,
        ..nested(&log, &["child"])
    };
    let mut machine = Uninitialized::new(level).resume(Leaf::Nested(Probe::new("root", &log)));

    let response = machine.handle((), &mut ());

    assert!(matches!(response, Ok(Response::Terminated)), "{response:?}");
    assert!(matches!(
        machine.termination(),
        Some(Termination::Exited(ChainExit::Out))
    ));
    // The record of the child holds its probe, so only the leaf of the root
    // drops.
    assert_eq!(*log.borrow(), ["root"]);

    machine.reset(&mut ());

    assert_eq!(*log.borrow(), ["root", "child"]);
}

#[test]
fn init_drops_the_chain_of_a_field_innermost_first() {
    let log = Log::default();
    let level = nested(&log, &["middle", "bottom"]);

    let machine = Uninitialized::new(level).init(&mut ());

    assert_eq!(*log.borrow(), ["bottom", "middle"]);
    assert_eq!(machine.state(), Some(&Leaf::Idle));
    assert_eq!(machine.active_below(), 0);
}

#[test]
fn reset_drops_the_active_chain_innermost_first() {
    let log = Log::default();
    let level = nested(&log, &["middle", "bottom"]);
    let mut machine = Uninitialized::new(level).resume(Leaf::Nested(Probe::new("root", &log)));

    machine.reset(&mut ());

    assert_eq!(*log.borrow(), ["bottom", "middle", "root"]);
    assert_eq!(machine.state(), Some(&Leaf::Idle));
    assert_eq!(machine.active_below(), 0);
}

#[test]
fn reset_clears_the_chain_of_a_field_whose_submachine_state_is_not_active() {
    let log = Log::default();
    let level = nested(&log, &["middle", "bottom"]);
    let mut machine = Uninitialized::new(level).resume(Leaf::Idle);

    assert_eq!(machine.active_below(), 2);

    machine.reset(&mut ());

    assert_eq!(*log.borrow(), ["bottom", "middle"]);
    assert_eq!(machine.state(), Some(&Leaf::Idle));
    assert_eq!(machine.active_below(), 0);
}
