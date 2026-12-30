//! Tests of what a generated parent does with the completion of a generated
//! child, with a failing completion function of the child, and with the results
//! of the entry of the child.
//!
//! The scenarios run in each combination of modes, with the same steps and the
//! same expected traces.

use sotu::{Failure, Response, Termination};

use super::rig::{init, run, send};
use super::states::door;
use super::states::signal::{Close, Command, Open};
use super::states::washer::{Error, Input, State, Washer};

/// The two targets that enter `Loading`, each with the command that selects it
/// and the effect of its transition: the variant of the state, and the result of
/// the function of the state.
const ENTRIES: [(Command, &str); 2] = [(Command::Load, "load"), (Command::Fill, "fill")];

#[test]
fn a_child_that_completes_while_the_parent_enters_it_completes_the_submachine_state_at_once() {
    for (command, effect) in ENTRIES {
        let mut washer = Washer::default();
        washer.door.seals = true;
        let (mut machine, _) = init(washer);

        let (result, trace) = send(&mut machine, Input::Command(command));

        assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
        assert_eq!(
            trace,
            [
                "idle.event",
                "idle.exit",
                effect,
                "loading.entry",
                "closed.entry",
                "closed.completion",
                "closed.exit",
                "seal",
                "loading.completion",
                "loading.exit",
                "loading.completed",
                "idle.entry",
            ]
        );
        assert_eq!(machine.state(), Some(&State::Idle));
        assert_eq!(machine.door.state(), None);
    }
}

#[test]
fn a_child_that_terminates_while_the_parent_enters_it_ends_the_root_machine() {
    for (command, effect) in ENTRIES {
        let mut washer = Washer::default();
        washer.door.halts = true;
        let (mut machine, _) = init(washer);

        let (result, trace) = send(&mut machine, Input::Command(command));

        assert!(matches!(result, Ok(Response::Terminated)), "{result:?}");
        // No exit behavior runs.
        assert_eq!(
            trace,
            [
                "idle.event",
                "idle.exit",
                effect,
                "loading.entry",
                "closed.entry",
                "closed.completion",
                "halt",
            ]
        );
        assert_eq!(machine.state(), None);
        assert!(!machine.is_poisoned());
        assert!(matches!(
            machine.termination(),
            Some(Termination::Terminated)
        ));
    }
}

#[test]
fn a_leaf_of_a_child_that_a_deep_history_restores_runs_its_completion_function() {
    let (mut machine, _) = init(Washer::default());

    run(&mut machine, Input::Command(Command::Fill));
    run(&mut machine, Input::Open(Open));
    run(&mut machine, Input::Command(Command::Stop));
    machine.door.leaves = true;
    let (result, trace) = send(&mut machine, Input::Command(Command::Recall));

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    // The history of `Tub` restores the door at `Opened`, whose completion
    // function goes to the exit point.
    assert_eq!(
        trace,
        [
            "idle.event",
            "idle.exit",
            "recall",
            "loading.entry",
            "opened.entry",
            "opened.completion",
            "opened.exit",
            "leave",
            "loading.exit",
            "depart",
            "idle.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Idle));
    assert_eq!(machine.door.state(), None);
}

// sotu[verify error.completion]
#[test]
fn a_failing_completion_function_of_the_child_keeps_the_entered_leaf() {
    let mut washer = Washer::default();
    washer.door.fail_completion = true;
    let (mut machine, _) = init(washer);

    let (result, trace) = send(&mut machine, Input::Command(Command::Fill));

    let Err(Failure::Completion { error }) = result else {
        panic!("{result:?}");
    };

    assert_eq!(error, Error::Door(door::Fault::Completion));
    assert_eq!(
        trace,
        [
            "idle.event",
            "idle.exit",
            "fill",
            "loading.entry",
            "closed.entry",
            "closed.completion",
        ]
    );
    // The submachine state is active and holds the leaf that the child entered.
    assert_eq!(machine.state(), Some(&State::Loading));
    assert_eq!(machine.door.state(), Some(&door::State::Closed));
    assert!(!machine.is_poisoned());
    assert!(machine.termination().is_none());

    // The completion event is consumed: the next event does not raise it again.
    let next = run(&mut machine, Input::Close(Close));

    assert_eq!(next, ["closed.event", "loading.event"]);
}

// sotu[verify error.completion]
#[test]
fn a_failing_completion_function_after_a_transition_of_the_child_keeps_the_entered_leaf() {
    let mut washer = Washer::default();
    washer.door.fail_completion = true;
    let (mut machine, _) = init(washer);

    // The completion function also fails while the parent enters the door.
    let (entered, _) = send(&mut machine, Input::Command(Command::Fill));
    assert!(
        matches!(entered, Err(Failure::Completion { .. })),
        "{entered:?}"
    );
    run(&mut machine, Input::Open(Open));

    let (result, trace) = send(&mut machine, Input::Close(Close));

    let Err(Failure::Completion { error }) = result else {
        panic!("{result:?}");
    };

    assert_eq!(error, Error::Door(door::Fault::Completion));
    assert_eq!(
        trace,
        [
            "opened.event",
            "opened.exit",
            "close",
            "closed.entry",
            "closed.completion",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Loading));
    assert_eq!(machine.door.state(), Some(&door::State::Closed));
    assert!(!machine.is_poisoned());
    assert!(machine.termination().is_none());

    let next = run(&mut machine, Input::Close(Close));

    assert_eq!(next, ["closed.event", "loading.event"]);
}

#[test]
fn a_failing_completion_function_of_the_child_after_an_entry_point_keeps_the_entered_leaf() {
    let mut washer = Washer::default();
    washer.door.fail_completion = true;
    let (mut machine, _) = init(washer);

    let (result, trace) = send(&mut machine, Input::Command(Command::Reload));

    let Err(Failure::Completion { error }) = result else {
        panic!("{result:?}");
    };

    assert_eq!(error, Error::Door(door::Fault::Completion));
    assert_eq!(
        trace,
        [
            "idle.event",
            "idle.exit",
            "reload",
            "loading.entry",
            "door.shut",
            "closed.entry",
            "closed.completion",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Loading));
    assert_eq!(machine.door.state(), Some(&door::State::Closed));
    assert!(!machine.is_poisoned());
    assert!(machine.termination().is_none());

    // The completion event is consumed, so the next step leaves the child
    // without a second completion.
    let next = run(&mut machine, Input::Command(Command::Stop));

    assert_eq!(
        next,
        [
            "loading.event",
            "closed.exit",
            "loading.exit",
            "stop",
            "idle.entry"
        ]
    );
}
