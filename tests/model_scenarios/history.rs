//! History targets of composite states that never exited, and shallow history.
//! This file also holds the hierarchy and the helpers of the other history
//! files.
//!
//! The hierarchy of the rig gets the final state `Over` in `Inner`, and the
//! three composite states `Outer`, `Inner` and `Side` record history of one
//! kind. With defaults, `Outer` has the default history target `Shallow` and
//! `Side` has `Aux`, each with the effect `Chosen`, so that a trace shows when
//! a default history target runs. A scenario moves the machine to the leaf that
//! it needs with events of `Idle`, and then sends the event that goes to the
//! history target.

use crate::model::{
    Answer, Call, Configuration, Event, HistoryKind, Model, Name, Response, Target,
};
use crate::rig::{Rig, active, effect, entry, event, exit, to_plain};

use HistoryKind::{Deep, Shallow};

// MARK: Shared helpers

/// Returns the hierarchy in which every composite state records history of the
/// kind `kind`.
pub fn hierarchy(kind: HistoryKind, defaults: bool) -> Rig {
    let (outer, side) = match defaults {
        true => (
            Some(Target::vertex("Shallow").with_effect("Chosen")),
            Some(Target::vertex("Aux").with_effect("Chosen")),
        ),
        false => (None, None),
    };

    Rig::new(Target::vertex("Idle"))
        .with(crate::model::Vertex::final_state("Over").inside("Inner"))
        .with_history_of("Outer", kind, outer)
        .with_history_of("Inner", kind, None)
        .with_history_of("Side", kind, side)
}

/// Returns the event that moves `from` to `to` without an effect.
pub fn go(rig: &mut Rig, from: Name, to: Name) -> Event {
    rig.event(&[(from, to_plain(to))])
}

/// Returns the event that moves `from` to `Idle`.
pub fn leave(rig: &mut Rig, from: Name) -> Event {
    go(rig, from, "Idle")
}

/// Returns the event that `Idle` answers with a transition to the history of
/// `composite`, with the effect `Taken`.
pub fn to_history(rig: &mut Rig, composite: Name) -> Event {
    let target = Target::history(composite).with_effect("Taken");

    rig.event(&[("Idle", Answer::Transition(target))])
}

/// Sends `event` and asserts that it caused a transition. Returns the trace.
pub fn moved(model: &mut Model, event: Event) -> Vec<Call> {
    let step = model.handle(event);

    assert_eq!(step.result, Ok(Response::Transitioned));

    step.trace
}

/// Returns the configuration of the model.
pub fn configuration(model: &Model) -> Option<Configuration> {
    model.configuration().cloned()
}

// MARK: Never active

#[test]
fn initial_history_target_of_a_composite_state_that_never_exited_runs_its_initial_transition() {
    let rig = Rig::new(Target::history("Outer").with_effect("Start"))
        .with_history_of("Outer", Shallow, None);

    let (model, trace) = rig.initialized();

    assert_eq!(
        trace,
        [
            effect("Start"),
            entry("Outer"),
            effect("OuterInitial"),
            entry("Inner"),
            effect("InnerInitial"),
            entry("Deep"),
        ]
    );
    assert_eq!(configuration(&model), active(&["Outer", "Inner", "Deep"]));
}

#[test]
fn history_target_of_a_composite_state_that_never_exited_runs_its_initial_transition() {
    let mut rig = hierarchy(Shallow, false);
    let resume = to_history(&mut rig, "Outer");
    let mut model = rig.started();

    let trace = moved(&mut model, resume);

    assert_eq!(
        trace,
        [
            event("Idle"),
            exit("Idle"),
            effect("Taken"),
            entry("Outer"),
            effect("OuterInitial"),
            entry("Inner"),
            effect("InnerInitial"),
            entry("Deep"),
        ]
    );
    assert_eq!(configuration(&model), active(&["Outer", "Inner", "Deep"]));
}

#[test]
fn history_target_of_either_kind_that_never_exited_enters_the_default_history_target() {
    for kind in [Shallow, Deep] {
        let mut rig = hierarchy(kind, true);
        let resume = to_history(&mut rig, "Outer");
        let mut model = rig.started();

        let trace = moved(&mut model, resume);

        assert_eq!(
            trace,
            [
                event("Idle"),
                exit("Idle"),
                effect("Taken"),
                entry("Outer"),
                effect("Chosen"),
                entry("Shallow"),
            ],
            "{kind:?}"
        );
        assert_eq!(configuration(&model), active(&["Outer", "Shallow"]));
    }
}

// MARK: Shallow history

/// Moves the machine from `Idle` to `from` and back to `Idle`, so that the
/// composite states above `from` have recorded it. Returns the model and the
/// event that goes to the history of `composite`.
pub fn exited_from(
    kind: HistoryKind,
    defaults: bool,
    from: Name,
    composite: Name,
) -> (Model, Event) {
    exited_through(kind, defaults, from, from, composite)
}

/// Like [`exited_from`], but the state `leaver` answers the event that goes
/// back to `Idle`. A final state has no handler, so the composite state that
/// contains it leaves.
pub fn exited_through(
    kind: HistoryKind,
    defaults: bool,
    from: Name,
    leaver: Name,
    composite: Name,
) -> (Model, Event) {
    let mut rig = hierarchy(kind, defaults);
    let enter = go(&mut rig, "Idle", from);
    let exit = leave(&mut rig, leaver);
    let resume = to_history(&mut rig, composite);
    let mut model = rig.started();

    moved(&mut model, enter);
    moved(&mut model, exit);

    (model, resume)
}

#[test]
fn shallow_history_enters_the_composite_state_above_a_deeper_leaf_by_default() {
    let (mut model, resume) = exited_from(Shallow, false, "Beside", "Outer");

    let trace = moved(&mut model, resume);

    // `Inner` is entered by default. Its initial transition makes `Deep` the
    // leaf, not the recorded `Beside`. The initial transition of `Outer` does
    // not run.
    assert_eq!(
        trace,
        [
            event("Idle"),
            exit("Idle"),
            effect("Taken"),
            entry("Outer"),
            entry("Inner"),
            effect("InnerInitial"),
            entry("Deep"),
        ]
    );
    assert_eq!(configuration(&model), active(&["Outer", "Inner", "Deep"]));
}

#[test]
fn shallow_history_restores_a_leaf_directly_in_the_composite_state() {
    let (mut model, resume) = exited_from(Shallow, false, "Shallow", "Outer");

    let trace = moved(&mut model, resume);

    assert_eq!(
        trace,
        [
            event("Idle"),
            exit("Idle"),
            effect("Taken"),
            entry("Outer"),
            entry("Shallow"),
        ]
    );
    assert_eq!(configuration(&model), active(&["Outer", "Shallow"]));
}

#[test]
fn shallow_history_of_an_inner_composite_state_enters_the_outer_one_without_its_initial_transition()
{
    let (mut model, resume) = exited_from(Shallow, false, "Beside", "Inner");

    let trace = moved(&mut model, resume);

    assert_eq!(
        trace,
        [
            event("Idle"),
            exit("Idle"),
            effect("Taken"),
            entry("Outer"),
            entry("Inner"),
            entry("Beside"),
        ]
    );
    assert_eq!(configuration(&model), active(&["Outer", "Inner", "Beside"]));
}

#[test]
fn the_default_history_target_is_not_used_after_a_composite_state_exited() {
    let (mut model, resume) = exited_from(Shallow, true, "Beside", "Outer");

    let trace = moved(&mut model, resume);

    assert_eq!(
        trace,
        [
            event("Idle"),
            exit("Idle"),
            effect("Taken"),
            entry("Outer"),
            entry("Inner"),
            effect("InnerInitial"),
            entry("Deep"),
        ]
    );
    assert_eq!(configuration(&model), active(&["Outer", "Inner", "Deep"]));
}
