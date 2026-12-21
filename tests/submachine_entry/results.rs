//! Tests of each result that the entry of a child through an entry point can
//! have.

use sotu::{Response, Termination};

use super::middle::Point;
use super::top::{Input, State, Top};
use super::{init, send};

#[test]
fn an_entry_point_to_a_final_state_completes_the_submachine_state() {
    let (mut machine, _) = init(Top::default());

    let (result, trace) = send(&mut machine, Input::Via(Point::Finish));

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    // The final state has no entry behavior. The completion event of `Dock`
    // exits the child and `Dock`, and the completion transition continues.
    assert_eq!(
        trace,
        [
            "idle.event",
            "idle.exit",
            "top.incoming",
            "frame.entry",
            "dock.entry",
            "point.finish",
            "dock.completion",
            "dock.exit",
            "frame.exit",
            "top.completed",
            "idle.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Idle));
}

#[test]
fn an_entry_point_to_the_terminate_pseudostate_ends_the_root_machine() {
    let (mut machine, _) = init(Top::default());

    let (result, trace) = send(&mut machine, Input::Via(Point::Stop));

    assert!(matches!(result, Ok(Response::Terminated)), "{result:?}");
    // The effect of the entry point runs, and no exit behavior runs.
    assert_eq!(
        trace,
        [
            "idle.event",
            "idle.exit",
            "top.incoming",
            "frame.entry",
            "dock.entry",
            "point.stop",
        ]
    );
    assert_eq!(machine.state(), None);
    assert!(!machine.is_poisoned());
    assert!(matches!(
        machine.termination(),
        Some(Termination::Terminated)
    ));
}
