//! Property tests that compare the fixture machines with the reference model
//! and with each other.
//!
//! Each model test runs a fixture machine and the model through the same random
//! sequence of steps. After every step it compares the response, the trace of
//! the behavior calls and the configuration. A step is an event, a call of
//! `reset`, or the re-creation of the machine at a configuration. The macro
//! generates each fixture machine. Each fixture exists for the blocking and for
//! the awaitable engine.
//!
//! Each equivalence test runs the blocking and the awaitable variant of a
//! fixture through the same random sequence of steps, and compares them after
//! every step.
//!
//! The crate denies warnings, missing documentation and the default lints of
//! clippy, because a user crate can deny the same lints.

#![cfg(feature = "macros")]
#![deny(warnings, missing_docs, clippy::all)]

#[allow(
    dead_code,
    reason = "each test crate uses a part of the shared support"
)]
#[path = "../common/mod.rs"]
mod common;
#[path = "../model/mod.rs"]
mod model;

mod answers;
mod awaitable;
mod composition;
mod cut;
mod drive;
mod flat;
mod harness;
mod hierarchy;
mod pseudostates;
mod reference;
mod subject;
mod twin;

use proptest_state_machine::prop_state_machine;

use awaitable::AwaitableSubject;
use cut::Cut;
use drive::Drive;
use subject::Subject;
use twin::Twin;

// MARK: Model tests

type FlatGenerated = Drive<Subject<flat::Generated>>;
type HierarchyGenerated = Drive<Subject<hierarchy::Generated>>;
type HierarchyGeneratedRecovering = Drive<Subject<hierarchy::GeneratedRecovering>>;
type PseudostatesGenerated = Drive<Subject<pseudostates::Generated>>;
type CompositionGenerated = Drive<Subject<composition::Generated>>;
type CompositionGeneratedRecovering = Drive<Subject<composition::GeneratedRecovering>>;

type AwaitableFlatGenerated = Drive<AwaitableSubject<flat::AwaitableGenerated>>;
type AwaitableHierarchyGenerated = Drive<AwaitableSubject<hierarchy::AwaitableGenerated>>;
type AwaitableHierarchyGeneratedRecovering =
    Drive<AwaitableSubject<hierarchy::AwaitableGeneratedRecovering>>;
type AwaitablePseudostatesGenerated = Drive<AwaitableSubject<pseudostates::AwaitableGenerated>>;
type AwaitableCompositionGenerated = Drive<AwaitableSubject<composition::AwaitableGenerated>>;
type AwaitableCompositionGeneratedRecovering =
    Drive<AwaitableSubject<composition::AwaitableGeneratedRecovering>>;

prop_state_machine! {
    #[test]
    fn hierarchy_generated(sequential 1..40 => HierarchyGenerated);

    #[test]
    fn hierarchy_generated_recovering(sequential 1..40 => HierarchyGeneratedRecovering);

    #[test]
    fn flat_generated(sequential 1..40 => FlatGenerated);

    #[test]
    fn pseudostates_generated(sequential 1..40 => PseudostatesGenerated);

    #[test]
    fn composition_generated(sequential 1..40 => CompositionGenerated);

    #[test]
    fn composition_generated_recovering(sequential 1..40 => CompositionGeneratedRecovering);

    #[test]
    fn awaitable_flat_generated(sequential 1..40 => AwaitableFlatGenerated);

    #[test]
    fn awaitable_hierarchy_generated(sequential 1..40 => AwaitableHierarchyGenerated);

    #[test]
    fn awaitable_hierarchy_generated_recovering(
        sequential 1..40 => AwaitableHierarchyGeneratedRecovering
    );

    #[test]
    fn awaitable_pseudostates_generated(sequential 1..40 => AwaitablePseudostatesGenerated);

    #[test]
    fn awaitable_composition_generated(sequential 1..40 => AwaitableCompositionGenerated);

    #[test]
    fn awaitable_composition_generated_recovering(
        sequential 1..40 => AwaitableCompositionGeneratedRecovering
    );
}

// MARK: Equivalence tests

type FlatGeneratedTwin = Twin<Subject<flat::Generated>, AwaitableSubject<flat::AwaitableGenerated>>;
type HierarchyGeneratedTwin =
    Twin<Subject<hierarchy::Generated>, AwaitableSubject<hierarchy::AwaitableGenerated>>;
type PseudostatesGeneratedTwin =
    Twin<Subject<pseudostates::Generated>, AwaitableSubject<pseudostates::AwaitableGenerated>>;
type CompositionGeneratedTwin =
    Twin<Subject<composition::Generated>, AwaitableSubject<composition::AwaitableGenerated>>;
type CompositionGeneratedRecoveringTwin = Twin<
    Subject<composition::GeneratedRecovering>,
    AwaitableSubject<composition::AwaitableGeneratedRecovering>,
>;
type HierarchyGeneratedRecoveringTwin = Twin<
    Subject<hierarchy::GeneratedRecovering>,
    AwaitableSubject<hierarchy::AwaitableGeneratedRecovering>,
>;

prop_state_machine! {
    #[test]
    fn equivalence_flat_generated(sequential 1..40 => FlatGeneratedTwin);

    #[test]
    fn equivalence_hierarchy_generated(sequential 1..40 => HierarchyGeneratedTwin);

    #[test]
    fn equivalence_pseudostates_generated(sequential 1..40 => PseudostatesGeneratedTwin);

    #[test]
    fn equivalence_composition_generated(sequential 1..40 => CompositionGeneratedTwin);

    #[test]
    fn equivalence_composition_generated_recovering(
        sequential 1..40 => CompositionGeneratedRecoveringTwin
    );

    #[test]
    fn equivalence_hierarchy_generated_recovering(
        sequential 1..40 => HierarchyGeneratedRecoveringTwin
    );
}

// MARK: Drop tests

type FlatGeneratedCut = Cut<flat::AwaitableGenerated>;
type HierarchyGeneratedCut = Cut<hierarchy::AwaitableGenerated>;
type HierarchyGeneratedRecoveringCut = Cut<hierarchy::AwaitableGeneratedRecovering>;
type PseudostatesGeneratedCut = Cut<pseudostates::AwaitableGenerated>;
type CompositionGeneratedCut = Cut<composition::AwaitableGenerated>;
type CompositionGeneratedRecoveringCut = Cut<composition::AwaitableGeneratedRecovering>;

prop_state_machine! {
    #[test]
    fn dropped_step_flat_generated(sequential 1..40 => FlatGeneratedCut);

    #[test]
    fn dropped_step_hierarchy_generated(sequential 1..40 => HierarchyGeneratedCut);

    #[test]
    fn dropped_step_pseudostates_generated(sequential 1..40 => PseudostatesGeneratedCut);

    #[test]
    fn dropped_step_composition_generated(sequential 1..40 => CompositionGeneratedCut);

    #[test]
    fn dropped_step_composition_generated_recovering(
        sequential 1..40 => CompositionGeneratedRecoveringCut
    );

    #[test]
    fn dropped_step_hierarchy_generated_recovering(
        sequential 1..40 => HierarchyGeneratedRecoveringCut
    );
}
