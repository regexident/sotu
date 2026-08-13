//! Property tests that compare the fixture machines with the reference model.
//!
//! Each test runs a fixture machine and the model through the same random
//! sequence of steps. After every step it compares the response, the trace of
//! the behavior calls and the configuration. A step is an event, a call of
//! `reset`, or the re-creation of the machine at a configuration.
//!
//! The crate denies warnings, missing documentation and the default lints of
//! clippy, because a user crate can deny the same lints.

#![deny(warnings, missing_docs, clippy::all)]

#[path = "../model/mod.rs"]
#[allow(
    dead_code,
    unused_imports,
    reason = "each test crate uses a part of the model"
)]
mod model;

mod awaitable;
mod drive;
mod flat;
mod harness;
mod hierarchy;
mod reference;
mod subject;

use proptest_state_machine::prop_state_machine;

use awaitable::AwaitableSubject;
use drive::Drive;
use subject::Subject;

type AwaitableFlatHandWritten = Drive<AwaitableSubject<flat::AwaitableHandWritten>>;
#[cfg(feature = "macros")]
type AwaitableFlatGenerated = Drive<AwaitableSubject<flat::AwaitableGenerated>>;
#[cfg(feature = "macros")]
type AwaitableHierarchyGenerated = Drive<AwaitableSubject<hierarchy::AwaitableGenerated>>;
#[cfg(feature = "macros")]
type AwaitableHierarchyGeneratedRecovering =
    Drive<AwaitableSubject<hierarchy::AwaitableGeneratedRecovering>>;
type AwaitableHierarchyHandWritten =
    Drive<AwaitableSubject<hierarchy::AwaitableHandWritten<false>>>;
type AwaitableHierarchyHandWrittenRecovering =
    Drive<AwaitableSubject<hierarchy::AwaitableHandWritten<true>>>;
type FlatHandWritten = Drive<Subject<flat::HandWritten>>;
#[cfg(feature = "macros")]
type FlatGenerated = Drive<Subject<flat::Generated>>;
type HierarchyHandWritten = Drive<Subject<hierarchy::HandWritten<false>>>;
type HierarchyHandWrittenRecovering = Drive<Subject<hierarchy::HandWritten<true>>>;
#[cfg(feature = "macros")]
type HierarchyGenerated = Drive<Subject<hierarchy::Generated>>;
#[cfg(feature = "macros")]
type HierarchyGeneratedRecovering = Drive<Subject<hierarchy::GeneratedRecovering>>;

prop_state_machine! {
    #[test]
    fn flat_hand_written(sequential 1..40 => FlatHandWritten);

    #[test]
    fn awaitable_flat_hand_written(sequential 1..40 => AwaitableFlatHandWritten);

    #[cfg(feature = "macros")]
    #[test]
    fn awaitable_flat_generated(sequential 1..40 => AwaitableFlatGenerated);

    #[cfg(feature = "macros")]
    #[test]
    fn awaitable_hierarchy_generated(sequential 1..40 => AwaitableHierarchyGenerated);

    #[cfg(feature = "macros")]
    #[test]
    fn awaitable_hierarchy_generated_recovering(
        sequential 1..40 => AwaitableHierarchyGeneratedRecovering
    );

    #[test]
    fn awaitable_hierarchy_hand_written(sequential 1..40 => AwaitableHierarchyHandWritten);

    #[test]
    fn awaitable_hierarchy_hand_written_recovering(
        sequential 1..40 => AwaitableHierarchyHandWrittenRecovering
    );

    #[test]
    fn hierarchy_hand_written(sequential 1..40 => HierarchyHandWritten);

    #[test]
    fn hierarchy_hand_written_recovering(sequential 1..40 => HierarchyHandWrittenRecovering);

    #[cfg(feature = "macros")]
    #[test]
    fn hierarchy_generated(sequential 1..40 => HierarchyGenerated);

    #[cfg(feature = "macros")]
    #[test]
    fn hierarchy_generated_recovering(sequential 1..40 => HierarchyGeneratedRecovering);

    #[cfg(feature = "macros")]
    #[test]
    fn flat_generated(sequential 1..40 => FlatGenerated);
}
