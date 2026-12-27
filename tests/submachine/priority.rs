//! Tests of the priority of conflicting transitions around a generated
//! submachine state.
//!
//! The event `Conflict` makes a transition in the submachine state and in the
//! composite state of the bay that contains it. The transition of the submachine
//! state fires, and the transition of the composite state does not run. The
//! scenarios run in each combination of modes, with the same steps and the same
//! expected traces.

use sotu::Response;

use super::rig::{init, run, send};
use super::states::bay::{Bay, Command, Input, State};
use super::states::pump::{Conflict, Step};

// uml[verify sm.evt.priority-partial-order]
// uml[verify sm.evt.priority-by-source-state]
// uml[verify sm.evt.priority-comparison]
#[test]
fn the_transition_of_the_submachine_state_fires_before_a_composite_state_of_the_parent() {
    let (mut machine, _) = init(Bay::default());

    run(&mut machine, Input::Command(Command::EnterA));
    run(&mut machine, Input::Step(Step));
    // The pump is now in `Idle`, which is not in a composite state.
    run(&mut machine, Input::Conflict(Conflict));
    let (result, trace) = send(&mut machine, Input::Conflict(Conflict));

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    // The pump has no transition for the event in `Idle`, so that the handler
    // of the submachine state answers before the composite state does.
    assert_eq!(
        trace,
        [
            "idle.event",
            "a.event",
            "idle.exit",
            "a.exit",
            "group.exit",
            "a.conflict",
            "idle.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Idle));
}
