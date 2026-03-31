use std::format;

use crate::tests::{
    Resolved, Washer, WasherComposite, WasherEffect, WasherExitPoint, WasherState, resolve,
};
use crate::{Outcome, Target};

#[test]
fn with_attaches_the_effect_to_the_target_of_a_transition() {
    let outcome = Outcome::<Washer>::Transition(Target::history(WasherComposite::Active))
        .with(WasherEffect::Beep);

    let Outcome::Transition(target) = outcome else {
        panic!("the outcome is not a `Transition`: {outcome:?}");
    };

    assert_eq!(resolve(&target), Resolved::History(WasherComposite::Active));
    assert_eq!(target.effect(), Some(&WasherEffect::Beep));
}

#[test]
fn with_attaches_the_effect_to_the_target_of_a_local_transition() {
    let outcome =
        Outcome::<Washer>::LocalTransition(Target::state(WasherState::Washing { cycles: 1 }))
            .with(WasherEffect::Drain);

    let Outcome::LocalTransition(target) = outcome else {
        panic!("the outcome is not a `LocalTransition`: {outcome:?}");
    };

    assert_eq!(
        resolve(&target),
        Resolved::State(WasherState::Washing { cycles: 1 })
    );
    assert_eq!(target.effect(), Some(&WasherEffect::Drain));
}

// `LocalTransition` takes an effect through `with`. `Handled` does not, because
// an internal transition has no target to carry the effect. A release build
// drops the effect without a panic, so the test exists only in debug builds.
// sotu[verify am.internal-kind]
#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "`Outcome::with` needs a `Transition` or a `LocalTransition`")]
fn with_rejects_the_internal_outcome_that_a_local_transition_accepts() {
    let _ = Outcome::<Washer>::Handled.with(WasherEffect::Beep);
}

#[test]
fn with_replaces_the_effect_of_the_target() {
    let outcome = Outcome::<Washer>::Transition(
        Target::exit(WasherExitPoint::Drained).with(WasherEffect::Beep),
    )
    .with(WasherEffect::Drain);

    let Outcome::Transition(target) = outcome else {
        panic!("the outcome is not a `Transition`: {outcome:?}");
    };

    assert_eq!(resolve(&target), Resolved::Exit(WasherExitPoint::Drained));
    assert_eq!(target.effect(), Some(&WasherEffect::Drain));
}

#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "`Outcome::with` needs a `Transition` or a `LocalTransition`")]
fn with_asserts_in_a_debug_build_if_the_outcome_has_no_target() {
    let _ = Outcome::<Washer>::Handled.with(WasherEffect::Beep);
}

#[cfg(not(debug_assertions))]
#[test]
fn with_returns_an_outcome_without_target_unchanged_in_a_release_build() {
    let handled = Outcome::<Washer>::Handled.with(WasherEffect::Beep);
    let unhandled = Outcome::<Washer>::Unhandled.with(WasherEffect::Beep);
    let deferred = Outcome::<Washer>::Defer.with(WasherEffect::Beep);

    assert_eq!(format!("{handled:?}"), "Handled");
    assert_eq!(format!("{unhandled:?}"), "Unhandled");
    assert_eq!(format!("{deferred:?}"), "Defer");
}

#[test]
fn debug_names_the_variant_and_shows_the_target() {
    let transition = Outcome::<Washer>::Transition(Target::terminate().with(WasherEffect::Beep));
    let local = Outcome::<Washer>::LocalTransition(Target::composite(WasherComposite::Cycle));

    assert_eq!(format!("{:?}", Outcome::<Washer>::Handled), "Handled");
    assert_eq!(format!("{:?}", Outcome::<Washer>::Unhandled), "Unhandled");
    assert_eq!(format!("{:?}", Outcome::<Washer>::Defer), "Defer");
    assert_eq!(
        format!("{transition:?}"),
        "Transition(Target { vertex: Terminate, effect: Some(Beep) })"
    );
    assert_eq!(
        format!("{local:?}"),
        "LocalTransition(Target { vertex: Composite(Cycle), effect: None })"
    );
}
