//! Tests of the priority of conflicting transitions across the boundary of a
//! submachine state.
//!
//! The event `Conflict` makes a transition in the leaf of the child, in the
//! composite state of the child, in the submachine state and in the composite
//! state of the parent. The transition of the nearest state fires. The
//! transitions of the other states do not run.

use sotu::Response;

use super::child::{self, Input as ChildInput};
use super::parent::{Input, Parent, State};
use super::{init, run, send};

// MARK: Order of the conflicting transitions

// uml[verify sm.evt.priority-partial-order]
// uml[verify sm.evt.priority-by-source-state]
// uml[verify sm.evt.priority-comparison]
#[test]
fn the_transition_of_the_leaf_of_the_child_fires_before_each_containing_state() {
    let (mut machine, _) = init(Parent::default());

    run(&mut machine, Input::ToA);
    let (result, trace) = send(&mut machine, Input::A(ChildInput::Conflict));

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    assert_eq!(
        trace,
        ["leaf.event", "leaf.exit", "child.conflict", "side.entry"]
    );
    assert_eq!(machine.state(), Some(&State::DockA));
    assert_eq!(machine.dock_a.state(), Some(&child::State::Side));
}

// uml[verify sm.evt.priority-partial-order]
// uml[verify sm.evt.priority-by-source-state]
// uml[verify sm.evt.priority-comparison]
#[test]
fn the_transition_of_a_composite_state_of_the_child_fires_before_the_submachine_state() {
    let (mut machine, _) = init(Parent::default());

    run(&mut machine, Input::ToA);
    run(&mut machine, Input::A(ChildInput::Step));
    let (result, trace) = send(&mut machine, Input::A(ChildInput::Conflict));

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    assert_eq!(
        trace,
        [
            "side.event",
            "region.event",
            "side.exit",
            "region.exit",
            "region.conflict",
            "idle.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::DockA));
    assert_eq!(machine.dock_a.state(), Some(&child::State::Idle));
}

// uml[verify sm.evt.priority-partial-order]
// uml[verify sm.evt.priority-by-source-state]
// uml[verify sm.evt.priority-comparison]
#[test]
fn the_transition_of_the_submachine_state_fires_before_a_composite_state_of_the_parent() {
    let (mut machine, _) = init(Parent::default());

    run(&mut machine, Input::ToA);
    run(&mut machine, Input::A(ChildInput::Step));
    // The child is now in `Idle`, which is not in a composite state.
    run(&mut machine, Input::A(ChildInput::Conflict));
    let (result, trace) = send(&mut machine, Input::A(ChildInput::Conflict));

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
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
