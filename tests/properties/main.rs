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

mod drive;
mod flat;
mod harness;
mod hierarchy;
mod reference;
mod subject;

use proptest_state_machine::prop_state_machine;

use drive::Drive;

type FlatHandWritten = Drive<flat::HandWritten>;
#[cfg(feature = "macros")]
type FlatGenerated = Drive<flat::Generated>;
type HierarchyHandWritten = Drive<hierarchy::HandWritten<false>>;
type HierarchyHandWrittenRecovering = Drive<hierarchy::HandWritten<true>>;
#[cfg(feature = "macros")]
type HierarchyGenerated = Drive<hierarchy::Generated>;
#[cfg(feature = "macros")]
type HierarchyGeneratedRecovering = Drive<hierarchy::GeneratedRecovering>;

prop_state_machine! {
    #[test]
    fn flat_hand_written(sequential 1..40 => FlatHandWritten);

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
