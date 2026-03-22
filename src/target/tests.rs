use std::format;

use crate::Target;
use crate::tests::{
    Resolved, Washer, WasherChoice, WasherComposite, WasherEffect, WasherExitPoint, WasherState,
    WasherSubmachineEntry, resolve,
};

/// Builds one target per constructor, with the vertex it must resolve to.
fn constructed() -> [(Target<Washer>, Resolved); 8] {
    let state = WasherState::Washing { cycles: 2 };
    let entry = WasherSubmachineEntry::Dryer(Some(5));

    [
        (Target::state(state.clone()), Resolved::State(state)),
        (
            Target::state(WasherState::Finished),
            Resolved::State(WasherState::Finished),
        ),
        (
            Target::composite(WasherComposite::Cycle),
            Resolved::Composite(WasherComposite::Cycle),
        ),
        (
            Target::history(WasherComposite::Active),
            Resolved::History(WasherComposite::Active),
        ),
        (
            Target::choice(WasherChoice::Spin),
            Resolved::Choice(WasherChoice::Spin),
        ),
        (Target::submachine(entry), Resolved::Submachine(entry)),
        (
            Target::exit(WasherExitPoint::Drained),
            Resolved::Exit(WasherExitPoint::Drained),
        ),
        (Target::terminate(), Resolved::Terminate),
    ]
}

#[test]
fn constructors_resolve_to_their_vertex_without_effect() {
    for (target, expected) in constructed() {
        assert_eq!(resolve(&target), expected);
        assert_eq!(target.effect(), None);
    }
}

#[test]
fn with_keeps_the_vertex_of_every_constructor() {
    for (target, expected) in constructed() {
        let target = target.with(WasherEffect::Beep);

        assert_eq!(resolve(&target), expected);
        assert_eq!(target.effect(), Some(&WasherEffect::Beep));
    }
}

#[test]
fn with_replaces_an_earlier_effect() {
    let target = Target::<Washer>::terminate()
        .with(WasherEffect::Beep)
        .with(WasherEffect::Drain);

    assert_eq!(resolve(&target), Resolved::Terminate);
    assert_eq!(target.effect(), Some(&WasherEffect::Drain));
}

#[test]
fn debug_shows_vertex_and_effect() {
    let with_effect = Target::<Washer>::history(WasherComposite::Active).with(WasherEffect::Beep);
    let without_effect = Target::<Washer>::terminate();

    assert_eq!(
        format!("{with_effect:?}"),
        "Target { vertex: History(Active), effect: Some(Beep) }"
    );
    assert_eq!(
        format!("{without_effect:?}"),
        "Target { vertex: Terminate, effect: None }"
    );
}
