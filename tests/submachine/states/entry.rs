//! Tests of the events and of the targets of a generated parent that runs a
//! generated child.
//!
//! The scenarios run in each combination of modes, with the same steps and the
//! same expected traces.

use sotu::{Response, Termination};

use super::door;
use super::rig::{StateMachine, init, run, send};
use super::signal::{Close, Command, Open, Seal};
use super::washer::{Input, State, Washer};

/// Returns a washer that has entered `Loading` through the default entry of
/// its door.
fn loading() -> StateMachine<Washer> {
    let (mut machine, _) = init(Washer::default());

    run(&mut machine, Input::Command(Command::Fill));

    machine
}

// MARK: Targets

#[test]
fn a_target_that_names_a_leaf_of_the_child_enters_the_child_at_its_initial_leaf() {
    let (mut machine, _) = init(Washer::default());

    let (result, trace) = send(&mut machine, Input::Command(Command::Load));

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    // The target names `Opened`, and the door runs its own initial transition.
    assert_eq!(
        trace,
        [
            "idle.event",
            "idle.exit",
            "load",
            "loading.entry",
            "closed.entry"
        ]
    );
    assert_eq!(machine.state(), Some(&State::Loading));
    assert_eq!(machine.door.state(), Some(&door::State::Closed));
}

#[test]
fn the_function_of_a_submachine_state_gives_a_target_that_enters_the_child_at_its_initial_leaf() {
    let (mut machine, _) = init(Washer::default());

    let (result, trace) = send(&mut machine, Input::Command(Command::Fill));

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    assert_eq!(
        trace,
        [
            "idle.event",
            "idle.exit",
            "fill",
            "loading.entry",
            "closed.entry"
        ]
    );
    assert_eq!(machine.state(), Some(&State::Loading));
    assert_eq!(machine.door.state(), Some(&door::State::Closed));
}

#[test]
fn a_child_that_the_parent_left_starts_again_at_its_initial_leaf() {
    let mut machine = loading();

    run(&mut machine, Input::Open(Open));
    run(&mut machine, Input::Command(Command::Stop));
    let trace = run(&mut machine, Input::Command(Command::Fill));

    assert_eq!(
        trace,
        [
            "idle.event",
            "idle.exit",
            "fill",
            "loading.entry",
            "closed.entry"
        ]
    );
    assert_eq!(machine.state(), Some(&State::Loading));
    assert_eq!(machine.door.state(), Some(&door::State::Closed));
}

// MARK: Events

// sotu[verify submachine.modes]
#[test]
fn an_event_of_the_child_is_handled_inside_the_child_and_the_parent_shows_the_new_leaf() {
    let mut machine = loading();

    let (result, trace) = send(&mut machine, Input::Open(Open));

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    // The handler of the submachine state does not run.
    assert_eq!(
        trace,
        ["closed.event", "closed.exit", "open", "opened.entry"]
    );
    assert_eq!(machine.state(), Some(&State::Loading));
    assert_eq!(machine.door.state(), Some(&door::State::Opened));

    let trace = run(&mut machine, Input::Close(Close));

    assert_eq!(
        trace,
        ["opened.event", "opened.exit", "close", "closed.entry"]
    );
    assert_eq!(machine.state(), Some(&State::Loading));
    assert_eq!(machine.door.state(), Some(&door::State::Closed));
}

#[test]
fn an_event_that_the_child_leaves_unhandled_goes_to_the_handler_of_the_submachine_state() {
    let mut machine = loading();

    let (result, trace) = send(&mut machine, Input::Close(Close));

    assert!(matches!(result, Ok(Response::Discarded)), "{result:?}");
    assert_eq!(trace, ["closed.event", "loading.event"]);
    assert_eq!(machine.state(), Some(&State::Loading));
    assert_eq!(machine.door.state(), Some(&door::State::Closed));
}

#[test]
fn an_event_of_the_parent_that_the_child_does_not_carry_goes_to_the_submachine_state() {
    let mut machine = loading();

    let (result, trace) = send(&mut machine, Input::Command(Command::Rinse));

    assert!(matches!(result, Ok(Response::Consumed)), "{result:?}");
    assert_eq!(trace, ["loading.event"]);
    assert_eq!(machine.state(), Some(&State::Loading));
    assert_eq!(machine.door.state(), Some(&door::State::Closed));
}

#[test]
fn the_parent_leaves_the_child_in_its_current_leaf_and_runs_the_exit_behaviors_in_order() {
    let mut machine = loading();

    run(&mut machine, Input::Open(Open));
    let (result, trace) = send(&mut machine, Input::Command(Command::Stop));

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    assert_eq!(
        trace,
        [
            "loading.event",
            "opened.exit",
            "loading.exit",
            "stop",
            "idle.entry"
        ]
    );
    assert_eq!(machine.state(), Some(&State::Idle));
}

// MARK: Completion

#[test]
fn a_child_that_reaches_a_final_state_completes_the_submachine_state() {
    let mut machine = loading();

    let (result, trace) = send(&mut machine, Input::Seal(Seal));

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    assert_eq!(
        trace,
        [
            "closed.event",
            "closed.exit",
            "seal",
            "loading.completion",
            "loading.exit",
            "loading.completed",
            "idle.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Idle));
}

// MARK: Results of the entry of the child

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
