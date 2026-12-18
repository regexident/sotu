//! Tests of the order in which the wrapper drops the active chain of a machine
//! when it starts the machine again, or when the caller drops a step before it
//! ends.
//!
//! The machine in this file is the `Level` of the nested chain in
//! `crate::tests::chain`. A leaf of a level holds a probe that writes its name
//! to a log when it drops, and the field of a level holds the child of its
//! submachine state. Each test builds a chain, runs the wrapper, and compares
//! the complete log, which has the names of the probes in the order of the drops.
//! Each behavior of the machine suspends once.

use core::future::Future;
use core::pin::pin;
use core::task::{Context, Poll, Waker};

use super::pending::{block_on, set_suspensions, suspend};
use crate::awaitable::{Behavior, Uninitialized};
use crate::tests::chain::{Leaf, Level, Log, Probe, nested};
use crate::{Never, Outcome, Target};

impl Behavior for Level {
    async fn state_event<'ctx, 'data: 'ctx>(
        &mut self,
        _state: &mut Leaf,
        _event: &(),
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, Never> {
        suspend().await;

        Ok(Outcome::Unhandled)
    }

    async fn composite_event<'ctx, 'data: 'ctx>(
        &mut self,
        composite: Never,
        _event: &(),
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, Never> {
        match composite {}
    }

    async fn effect<'ctx, 'data: 'ctx>(
        &mut self,
        effect: Never,
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Never> {
        match effect {}
    }

    async fn choice<'ctx, 'data: 'ctx>(
        &mut self,
        choice: Never,
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Target<Self>, Never> {
        match choice {}
    }
}

/// Polls `future` once, asserts that the poll returns `Pending`, and drops the
/// future.
fn drop_after_first_poll<F: Future>(future: F) {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());

    assert!(matches!(future.as_mut().poll(&mut context), Poll::Pending));
}

#[test]
fn init_drops_the_chain_of_a_field_innermost_first() {
    let log = Log::default();
    let level = nested(&log, &["middle", "bottom"]);

    let machine = block_on(1, Uninitialized::new(level).init(&mut ()));

    assert_eq!(*log.borrow(), ["bottom", "middle"]);
    assert_eq!(machine.state(), Some(&Leaf::Idle));
    assert_eq!(machine.active_below(), 0);
}

#[test]
fn try_init_drops_the_chain_of_a_field_innermost_first() {
    let log = Log::default();
    let level = nested(&log, &["middle", "bottom"]);

    let machine = block_on(1, Uninitialized::new(level).try_init(&mut ()))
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

    block_on(1, machine.reset(&mut ()));

    assert_eq!(*log.borrow(), ["bottom", "middle", "root"]);
    assert_eq!(machine.state(), Some(&Leaf::Idle));
    assert_eq!(machine.active_below(), 0);
}

#[test]
fn try_reset_drops_the_active_chain_innermost_first() {
    let log = Log::default();
    let level = nested(&log, &["child"]);
    let mut machine = Uninitialized::new(level).resume(Leaf::Nested(Probe::new("root", &log)));

    let result = block_on(1, machine.try_reset(&mut ()));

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

    block_on(1, machine.reset(&mut ()));

    assert_eq!(*log.borrow(), ["bottom", "middle"]);
    assert_eq!(machine.state(), Some(&Leaf::Idle));
    assert_eq!(machine.active_below(), 0);
}

#[test]
fn a_dropped_step_drops_the_chain_of_a_field_innermost_first_and_the_leaf_last() {
    let log = Log::default();
    let level = nested(&log, &["middle", "bottom"]);
    let mut machine = Uninitialized::new(level).resume(Leaf::Busy(Probe::new("root", &log)));

    set_suspensions(1);
    drop_after_first_poll(machine.handle((), &mut ()));

    assert_eq!(*log.borrow(), ["bottom", "middle", "root"]);
    assert!(machine.is_poisoned());
    assert_eq!(machine.active_below(), 0);
}
