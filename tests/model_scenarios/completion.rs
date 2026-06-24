//! The completion events of simple states and of final states.

use crate::model::{Answer, Response, Target};
use crate::rig::{Rig, active, completion, effect, entry, event, exit, to, to_plain};

/// The completion functions of `Idle`, `Shallow` and `Aux` link the three
/// states: `Idle` goes to `Shallow` with an effect, `Shallow` goes to `Aux`, and
/// `Aux` answers `Unhandled`.
fn chain(rig: Rig) -> Rig {
    rig.completing("Idle", to("Shallow"))
        .completing("Shallow", to_plain("Aux"))
        .completing("Aux", Answer::Unhandled)
}

#[test]
fn chain_of_completion_transitions_runs_in_one_handle_call() {
    let mut rig = chain(Rig::new(Target::vertex("Beside")));
    let answers = rig.event(&[("Beside", to_plain("Idle"))]);
    let mut model = rig.started();

    let step = model.handle(answers);

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        [
            event("Beside"),
            exit("Beside"),
            exit("Inner"),
            exit("Outer"),
            entry("Idle"),
            completion("Idle"),
            exit("Idle"),
            effect("Taken"),
            entry("Outer"),
            entry("Shallow"),
            completion("Shallow"),
            exit("Shallow"),
            exit("Outer"),
            entry("Side"),
            entry("Aux"),
            completion("Aux"),
        ]
    );
    assert_eq!(model.configuration().cloned(), active(&["Side", "Aux"]));
    assert!(!model.is_poisoned());
}

#[test]
fn init_raises_the_completion_event_of_the_initial_leaf() {
    let (model, trace) = chain(Rig::new(Target::vertex("Idle"))).initialized();

    assert_eq!(
        trace,
        [
            entry("Idle"),
            completion("Idle"),
            exit("Idle"),
            effect("Taken"),
            entry("Outer"),
            entry("Shallow"),
            completion("Shallow"),
            exit("Shallow"),
            exit("Outer"),
            entry("Side"),
            entry("Aux"),
            completion("Aux"),
        ]
    );
    assert_eq!(model.configuration().cloned(), active(&["Side", "Aux"]));
}

#[test]
fn unhandled_completion_is_called_once_for_the_entry_and_not_for_internal_events() {
    let mut rig = Rig::new(Target::vertex("Idle")).completing("Idle", Answer::Unhandled);
    let internal = rig.event(&[("Idle", Answer::Handled)]);
    let (mut model, trace) = rig.initialized();

    assert_eq!(trace, [entry("Idle"), completion("Idle")]);

    for _ in 0..2 {
        let step = model.handle(internal);

        assert_eq!(step.result, Ok(Response::Consumed));
        assert_eq!(step.trace, [event("Idle")]);
        assert_eq!(model.configuration().cloned(), active(&["Idle"]));
    }
}

#[test]
fn completion_event_is_raised_again_after_the_state_is_entered_again() {
    let mut rig = Rig::new(Target::vertex("Idle")).completing("Idle", Answer::Unhandled);
    let answers = rig.event(&[("Idle", to_plain("Idle"))]);
    let mut model = rig.started();

    let step = model.handle(answers);

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        [
            event("Idle"),
            exit("Idle"),
            entry("Idle"),
            completion("Idle")
        ]
    );
}

// MARK: Final state in a composite state

#[test]
fn final_state_completes_its_composite_state_which_exits_after_no_exit_of_the_final_state() {
    let mut rig = Rig::new(Target::vertex("Idle")).completing("Side", to("Idle"));
    let answers = rig.event(&[("Idle", to_plain("Finished"))]);
    let mut model = rig.started();

    let step = model.handle(answers);

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        [
            event("Idle"),
            exit("Idle"),
            entry("Side"),
            completion("Side"),
            exit("Side"),
            effect("Taken"),
            entry("Idle"),
        ]
    );
    assert_eq!(model.configuration().cloned(), active(&["Idle"]));
}

#[test]
fn completion_transition_of_a_composite_state_to_a_substate_exits_and_enters_the_composite_state() {
    let mut rig = Rig::new(Target::vertex("Idle")).completing("Side", to_plain("Aux"));
    let answers = rig.event(&[("Idle", to_plain("Finished"))]);
    let mut model = rig.started();

    let step = model.handle(answers);

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        [
            event("Idle"),
            exit("Idle"),
            entry("Side"),
            completion("Side"),
            exit("Side"),
            entry("Side"),
            entry("Aux"),
        ]
    );
    assert_eq!(model.configuration().cloned(), active(&["Side", "Aux"]));
}

#[test]
fn unhandled_completion_of_a_composite_state_keeps_the_final_state_for_later_events() {
    let mut rig = Rig::new(Target::vertex("Idle")).completing("Side", Answer::Unhandled);
    let finish = rig.event(&[("Idle", to_plain("Finished"))]);
    let leave = rig.event(&[("Side", to_plain("Idle"))]);
    let mut model = rig.started();

    let step = model.handle(finish);

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        [
            event("Idle"),
            exit("Idle"),
            entry("Side"),
            completion("Side"),
        ]
    );
    assert_eq!(
        model.configuration().cloned(),
        active(&["Side", "Finished"])
    );

    let step = model.handle(leave);

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(step.trace, [event("Side"), exit("Side"), entry("Idle")]);
    assert_eq!(model.configuration().cloned(), active(&["Idle"]));
}
