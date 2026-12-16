//! The results that the entry of a child through an entry point can have: a
//! child that completes, a terminate pseudostate and the failure of each
//! function that the entry calls.
//!
//! The machines are the ones of "submachine_entry.rs".

use crate::model::{
    Answer, Call, Configuration, Description, Failure, Response, Rule, Target, Termination,
};
use crate::rig::{completion, effect, entry, event as handler, exit};
use crate::submachine_entry::{
    LEAVE, VIA_BROKEN, VIA_CORE, VIA_FAIL, VIA_FINISH, VIA_STOP, after_dock, docked, event, middle,
    started, top,
};

/// Returns `middle` in which the completion function of `Core` answers
/// `Unhandled`.
fn completing_core(mut middle: Description) -> Description {
    for vertex in &mut middle.vertices {
        if vertex.name == "Core" {
            vertex.completion = Some(vec![Rule::always(Answer::Unhandled)]);
        }
    }

    middle
}

#[test]
fn an_entry_point_to_a_final_state_completes_the_submachine_state() {
    let mut model = started(top(middle()));

    let step = model.handle(event(VIA_FINISH));

    assert_eq!(step.result, Ok(Response::Transitioned));
    // The final state has no entry behavior. The completion event of `Dock`
    // exits the child and `Dock`, and the completion transition continues.
    assert_eq!(
        step.trace,
        after_dock(&[
            effect("point.finish"),
            completion("Dock"),
            exit("Dock"),
            exit("Frame"),
            effect("top.completed"),
            entry("Idle"),
        ])
    );
    assert_eq!(
        model.configuration().cloned(),
        Some(Configuration::of(&["Idle"]))
    );
}

#[test]
fn an_entry_point_to_the_terminate_pseudostate_ends_the_root_machine() {
    let mut model = started(top(middle()));

    let step = model.handle(event(VIA_STOP));

    assert_eq!(step.result, Ok(Response::Terminated));
    // The effect of the entry point runs, and no exit behavior runs.
    assert_eq!(step.trace, after_dock(&[effect("point.stop")]));
    assert_eq!(model.configuration(), None);
    assert!(!model.is_poisoned());
    assert_eq!(model.termination(), Some(Termination::Terminated));
}

#[test]
fn a_failing_effect_of_an_entry_point_fails_the_transition_and_the_parent_recovers() {
    let recovering =
        top(middle().with_recovery(Target::vertex("Done"))).with_recovery(Target::vertex("Idle"));
    let mut model = started(recovering);

    model.arm(effect("point.fail"));

    let step = model.handle(event(VIA_FAIL));

    // The failure occurs while the parent enters the child, so the parent
    // recovers, also if the child has a recovery function.
    assert_eq!(
        step.result,
        Err(Failure::Execution {
            error: effect("point.fail"),
            recovered: true,
        })
    );
    assert_eq!(
        step.trace,
        after_dock(&[effect("point.fail"), Call::recovery(), entry("Idle")])
    );
    assert_eq!(
        model.configuration().cloned(),
        Some(Configuration::of(&["Idle"]))
    );
    assert!(!model.is_poisoned());
}

#[test]
fn a_failing_effect_of_an_entry_point_poisons_a_parent_without_a_recovery_function() {
    let mut model = started(top(middle()));

    model.arm(effect("point.fail"));

    let step = model.handle(event(VIA_FAIL));

    assert_eq!(
        step.result,
        Err(Failure::Execution {
            error: effect("point.fail"),
            recovered: false,
        })
    );
    assert_eq!(step.trace, after_dock(&[effect("point.fail")]));
    assert_eq!(model.configuration(), None);
    assert!(model.is_poisoned());
}

#[test]
fn a_failing_effect_of_the_entry_point_of_a_grandchild_fails_the_transition_of_the_parent() {
    let recovering =
        top(middle().with_recovery(Target::vertex("Done"))).with_recovery(Target::vertex("Idle"));
    let mut model = started(recovering);

    model.arm(effect("inner.broken"));

    let step = model.handle(event(VIA_BROKEN));

    // The parent recovers, because the failure occurs while it enters `Dock`.
    assert_eq!(
        step.result,
        Err(Failure::Execution {
            error: effect("inner.broken"),
            recovered: true,
        })
    );
    assert_eq!(
        step.trace,
        after_dock(&[
            effect("point.inner_broken"),
            entry("Slot"),
            effect("inner.broken"),
            Call::recovery(),
            entry("Idle"),
        ])
    );
    assert_eq!(
        model.configuration().cloned(),
        Some(Configuration::of(&["Idle"]))
    );
}

#[test]
fn a_failing_completion_function_of_the_child_keeps_the_leaf_of_an_entry_point() {
    let mut model = started(top(completing_core(middle())));

    model.arm(completion("Core"));

    let step = model.handle(event(VIA_CORE));

    assert_eq!(
        step.result,
        Err(Failure::Completion {
            error: completion("Core"),
        })
    );
    assert_eq!(
        step.trace,
        after_dock(&[
            effect("point.core"),
            entry("Shell"),
            entry("Core"),
            completion("Core"),
        ])
    );
    assert_eq!(
        model.configuration().cloned(),
        docked(Configuration::of(&["Shell", "Core"]))
    );
    assert!(!model.is_poisoned());

    // The completion event is consumed, so the next step leaves the child
    // without a second completion.
    model.disarm();

    let next = model.handle(event(LEAVE));

    assert_eq!(
        next.trace,
        [
            handler("Dock"),
            exit("Core"),
            exit("Shell"),
            exit("Dock"),
            exit("Frame"),
            effect("top.leave"),
            entry("Idle"),
        ]
    );
}
