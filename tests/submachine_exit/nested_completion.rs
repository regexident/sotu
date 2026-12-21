//! Tests of a completion transition to an exit point through two submachine
//! states.
//!
//! `Outer` has a submachine state `Slot` whose child is `Top`. `Top` has a
//! submachine state `Dock` whose child has the states with the completion
//! functions.

use sotu::{Response, Termination};

use super::outer::State;
use super::rig::{init, send};
use super::root::Root;
use crate::leaver::{self, Event};

// sotu[verify submachine.continuation]
#[test]
fn a_completion_exit_through_two_submachine_states_runs_the_exits_from_the_inside_to_the_outside() {
    let mut root = Root::default();

    root.top.leaver.relay = leaver::Exit::Quit;

    let (mut machine, _) = init(root);

    let (result, trace) = send(&mut machine, Event::Relay);

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    // The grandchild finishes its transition, and `Top` runs its part for `Dock`
    // and reaches its own exit point. Only then the outer machine runs its part
    // for `Slot`.
    assert_eq!(
        trace,
        [
            "leaf.event",
            "leaf.exit",
            "relay.entry",
            "relay.completion",
            "relay.exit",
            "room.exit",
            "hall.exit",
            "leaver.quit",
            "dock.exit",
            "frame.exit",
            "top.leave",
            "slot.exit",
            "shell.exit",
            "outer.landing",
            "harbor.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Harbor));
    assert_eq!(machine.top.state(), None);
    assert_eq!(machine.top.leaver.state(), None);
}

// sotu[verify submachine.exit-terminate]
#[test]
fn an_outer_continuation_that_terminates_after_a_completion_choice_exits_the_submachine_states_only()
 {
    let mut root = Root::default();

    root.top.leaver.pick = leaver::Exit::Sink;

    let (mut machine, _) = init(root);

    let (result, trace) = send(&mut machine, Event::Switch);

    assert!(matches!(result, Ok(Response::Terminated)), "{result:?}");
    // The middle machine runs its whole transition, with its exit behaviors,
    // before the outer machine ends. The outer machine exits `Slot` and runs its
    // effect, and it exits no composite state.
    assert_eq!(
        trace,
        [
            "leaf.event",
            "leaf.exit",
            "switch.entry",
            "switch.completion",
            "switch.exit",
            "leaver.choice",
            "room.exit",
            "hall.exit",
            "leaver.picked",
            "dock.exit",
            "frame.exit",
            "top.sink",
            "slot.exit",
            "outer.terminate",
        ]
    );
    assert_eq!(machine.state(), None);
    assert_eq!(machine.top.state(), None);
    assert_eq!(machine.top.leaver.state(), None);
    assert!(!machine.is_poisoned());
    assert!(matches!(
        machine.termination(),
        Some(Termination::Terminated)
    ));
}
