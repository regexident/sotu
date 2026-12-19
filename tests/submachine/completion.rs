//! Tests of the completion event of a submachine state.

use sotu::Response;

use super::child::{self, Input as ChildInput};
use super::parent::{Input, Parent, State};
use super::{init, run, send};

// uml[verify sm.trans.completion-submachine-state]
#[test]
fn a_child_that_reaches_a_final_state_completes_the_submachine_state_in_the_same_step() {
    let (mut machine, _) = init(Parent::default());

    run(&mut machine, Input::ToA);
    let (result, trace) = send(&mut machine, Input::A(ChildInput::Finish));

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    assert_eq!(
        trace,
        [
            "leaf.event",
            "leaf.exit",
            "region.exit",
            "child.finish",
            "a.completion",
            "a.exit",
            "group.exit",
            "a.completed",
            "idle.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Idle));
}

#[test]
fn a_completion_chain_of_the_child_ends_in_the_step_that_enters_the_submachine_state() {
    let mut parent = Parent::default();
    parent.dock_a.quick = true;
    let (mut machine, _) = init(parent);

    let (result, trace) = send(&mut machine, Input::ToA);

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    assert_eq!(
        trace,
        [
            "idle.event",
            "idle.exit",
            "to_a",
            "group.entry",
            "a.entry",
            "child.initial",
            "region.entry",
            "leaf.entry",
            "leaf.completion",
            "leaf.exit",
            "region.exit",
            "child.finish",
            "a.completion",
            "a.exit",
            "group.exit",
            "a.completed",
            "idle.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Idle));
    assert_eq!(machine.dock_a.entered, 1);
}

#[test]
fn a_final_child_without_a_completion_function_stays_and_the_submachine_state_handles_events() {
    let (mut machine, _) = init(Parent::default());

    run(&mut machine, Input::ToB);
    let (finish, finish_trace) = send(&mut machine, Input::B(ChildInput::Finish));

    assert!(matches!(finish, Ok(Response::Transitioned)), "{finish:?}");
    assert_eq!(
        finish_trace,
        ["leaf.event", "leaf.exit", "region.exit", "child.finish"]
    );
    assert_eq!(machine.state(), Some(&State::DockB));
    assert_eq!(machine.dock_b.state(), Some(&child::State::Done));

    // `Leaf` would handle `Step`, but the child is final and handles nothing.
    let (step, step_trace) = send(&mut machine, Input::B(ChildInput::Step));

    assert!(matches!(step, Ok(Response::Consumed)), "{step:?}");
    assert_eq!(step_trace, ["b.event"]);
    assert_eq!(machine.state(), Some(&State::DockB));
    assert_eq!(machine.dock_b.state(), Some(&child::State::Done));
}
