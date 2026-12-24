//! Tests of the order in which the wrapper drops the active chain of a machine
//! when it starts the machine again.
//!
//! The machine in this file is the `Level` of the nested chain in
//! `crate::tests::chain`. A leaf of a level holds a probe that writes its name
//! to a log when it drops, and the field of a level holds the child of its
//! submachine state. Each test builds a chain, starts the machine, and compares
//! the complete log, which has the names of the probes in the order of the drops.

use crate::blocking::{Behavior, Uninitialized};
use crate::tests::chain::{Leaf, Level, Log, Probe, nested};
use crate::{Never, Outcome, Target};

impl Behavior for Level {
    fn state_event(
        &mut self,
        _state: &mut Leaf,
        _event: &(),
        _context: &mut (),
    ) -> Result<Outcome<Self>, Never> {
        Ok(Outcome::Unhandled)
    }

    fn composite_event(
        &mut self,
        composite: Never,
        _event: &(),
        _context: &mut (),
    ) -> Result<Outcome<Self>, Never> {
        match composite {}
    }

    fn effect(&mut self, effect: Never, _context: &mut ()) -> Result<(), Never> {
        match effect {}
    }

    fn choice(&mut self, choice: Never, _context: &mut ()) -> Result<Target<Self>, Never> {
        match choice {}
    }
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
fn try_init_drops_the_chain_of_a_field_innermost_first() {
    let log = Log::default();
    let level = nested(&log, &["middle", "bottom"]);

    let machine = Uninitialized::new(level)
        .try_init(&mut ())
        .unwrap_or_else(|failure| match failure.error {});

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
fn try_reset_drops_the_active_chain_innermost_first() {
    let log = Log::default();
    let level = nested(&log, &["child"]);
    let mut machine = Uninitialized::new(level).resume(Leaf::Nested(Probe::new("root", &log)));

    let result = machine.try_reset(&mut ());

    assert!(result.is_ok());
    assert_eq!(*log.borrow(), ["child", "root"]);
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
