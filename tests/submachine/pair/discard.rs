//! Scenarios of the drop of the configurations in the fields of the submachine
//! states.
//!
//! The machines are the parent, a parent as its child, and the child below
//! both. Each active state of the chain holds a marker, so the trace shows the
//! order of the drops between the behaviors. Only a hand-written machine can
//! hold data in a submachine state.

use sotu::blocking::{StateMachine, Uninitialized};
use sotu::{Failure, Response, Submachine, Termination};

use super::child::{Child, Event, Fault, Marker, State as ChildState, take_drops};
use super::parent::{Parent, State};
use crate::Trace;
use crate::steps_blocking::{Step, send};

/// The machine of these scenarios: a root parent, its child parent and the
/// child of that parent.
type Root = Parent<Parent<Child>>;

/// Returns the child parent in `DockA`, with its child in `Leaf`. The markers
/// of the two states write `dock` and `leaf` when they drop.
fn docked(dock: &'static str, leaf: &'static str) -> Submachine<Parent<Child>> {
    let child = Submachine::resume(Child::default(), ChildState::Leaf(Some(Marker(leaf))));
    let parent = Parent {
        dock_a: child,
        ..Parent::default()
    };

    Submachine::resume(parent, State::DockA(Some(Marker(dock))))
}

/// Returns a root parent that resumed in `DockA`, with the whole chain of
/// configurations in the fields.
fn resumed_chain() -> StateMachine<Root> {
    let root = Parent {
        dock_a: docked("drop.middle", "drop.leaf"),
        root: true,
        ..Parent::default()
    };

    Uninitialized::new(root).resume(State::DockA(Some(Marker("drop.top"))))
}

/// Sends `event` to `machine` and returns the result with the trace of the
/// step, which ends with the drops after the last behavior.
fn send_with_drops(machine: &mut StateMachine<Root>, event: Event) -> Step<Root> {
    let (result, mut trace): (_, Trace) = send(machine, event);

    trace.append(&mut take_drops());

    (result, trace)
}

// sotu[verify submachine.encapsulation]
// sotu[verify error.execution]
#[test]
fn a_child_that_fails_without_recovery_leaves_no_state_and_drops_innermost_first() {
    let mut machine = resumed_chain();

    machine.dock_a.dock_a.fail_exit = true;

    let (result, trace) = send_with_drops(&mut machine, Event::Renew);

    let Err(Failure::Execution(failed)) = result else {
        panic!("{result:?}");
    };

    assert_eq!(failed.error, Fault);
    assert!(failed.recovered);
    // The leaf of the child drops first, then the target that the child did not
    // enter, and then the chain, all before the recovery function of the root.
    // The recovery runs no exit behavior of a dock.
    assert_eq!(
        trace,
        [
            "leaf.event",
            "leaf.exit",
            "drop.leaf",
            "drop.next",
            "drop.middle",
            "drop.top",
            "parent.recovery",
            "idle.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Idle));
    assert_eq!(machine.dock_a.state(), None);
    assert_eq!(machine.dock_a.dock_a.state(), None);
}

// sotu[verify error.recovery+1]
#[test]
fn a_child_that_fails_after_a_choice_drops_the_kept_leaf_before_the_target_that_it_did_not_enter() {
    let root = Parent::<Child> {
        dock_a: Submachine::resume(
            Child {
                fail_again: true,
                ..Child::default()
            },
            ChildState::Leaf(Some(Marker("drop.leaf"))),
        ),
        root: true,
        ..Parent::default()
    };
    let mut machine = Uninitialized::new(root).resume(State::DockA(Some(Marker("drop.top"))));

    let (result, mut trace): (_, Trace) = send(&mut machine, Event::Pick);
    trace.append(&mut take_drops());

    let Err(Failure::Execution(failed)) = result else {
        panic!("{result:?}");
    };

    assert_eq!(failed.error, Fault);
    assert!(failed.recovered);
    // The machines have exit points, so the child keeps the leaf while the
    // choice can still lead to one of them.
    assert_eq!(
        trace,
        [
            "leaf.event",
            "leaf.exit",
            "child.choice",
            "child.again",
            "drop.leaf",
            "drop.next",
            "drop.top",
            "parent.recovery",
            "idle.entry",
        ]
    );
}

// sotu[verify error.recovery+1]
#[test]
fn a_child_that_a_failed_recovery_segment_entered_leaves_no_state_and_drops_innermost_first() {
    let mut machine = resumed_chain();

    // The child parent recovers into its dock, and the completion transition of
    // the dock then fails.
    machine.dock_a.gives_up = true;
    machine.dock_a.halts = true;
    machine.dock_a.failing_effect = Some("a.halt");
    machine.dock_a.dock_a.fail_exit = true;

    let (result, trace) = send_with_drops(&mut machine, Event::Renew);

    let Err(Failure::Execution(failed)) = result else {
        panic!("{result:?}");
    };

    assert_eq!(failed.error, Fault);
    assert!(failed.recovered);
    assert_eq!(
        trace,
        [
            "leaf.event",
            "leaf.exit",
            "drop.leaf",
            "drop.next",
            "drop.middle",
            "parent.give_up_recovery",
            "parent.recall",
            "frame.entry",
            "a.entry",
            "child.filed",
            "a.completion",
            "a.halt",
            "drop.record",
            "drop.top",
            "parent.recovery",
            "idle.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Idle));
    assert_eq!(machine.dock_a.state(), None);
    assert_eq!(machine.dock_a.dock_a.state(), None);
}

// sotu[verify error.recovery+1]
#[test]
fn a_child_that_recovered_leaves_no_state_if_the_completion_transition_of_its_parent_fails() {
    let root = Parent::<Child> {
        dock_a: Submachine::resume(
            Child {
                fail_exit: true,
                recovers: true,
                ..Child::default()
            },
            ChildState::Leaf(Some(Marker("drop.leaf"))),
        ),
        root: false,
        halts: true,
        failing_effect: Some("a.halt"),
        ..Parent::default()
    };
    let mut machine = Uninitialized::new(root).resume(State::DockA(Some(Marker("drop.top"))));

    let (result, mut trace): (_, Trace) = send(&mut machine, Event::Renew);
    trace.append(&mut take_drops());

    let Err(Failure::Execution(failed)) = result else {
        panic!("{result:?}");
    };

    assert_eq!(failed.error, Fault);
    assert!(!failed.recovered);
    // The transition to terminate exits no state, so the child is still in the
    // final state of its recovery when the effect fails.
    assert_eq!(
        trace,
        [
            "leaf.event",
            "leaf.exit",
            "drop.leaf",
            "drop.next",
            "child.recovery",
            "a.completion",
            "a.halt",
            "drop.top",
        ]
    );
    assert!(machine.is_poisoned());
    assert_eq!(machine.state(), None);
    assert_eq!(machine.dock_a.state(), None);
}

// sotu[verify error.recovery+1]
#[test]
fn a_failing_effect_before_terminate_keeps_the_record_of_the_exited_child() {
    let child = Child::default();
    let root = Parent {
        dock_b: Submachine::resume(child, ChildState::Leaf(Some(Marker("drop.record")))),
        root: true,
        halts: true,
        failing_effect: Some("b.out"),
        ..Parent::<Child>::default()
    };
    let mut machine = Uninitialized::new(root).resume(State::DockB);

    let (result, mut trace): (_, Trace) = send(&mut machine, Event::Leave);
    trace.append(&mut take_drops());

    let Err(Failure::Execution(failed)) = result else {
        panic!("{result:?}");
    };

    assert_eq!(failed.error, Fault);
    assert!(failed.recovered);
    // The choice after `DockB` gives terminate, so the transition keeps the
    // exited `DockB`. Its drop after the failure discards no child, so
    // `drop.record` is not in the trace.
    assert_eq!(
        trace,
        [
            "leaf.event",
            "leaf.exit",
            "region.exit",
            "child.out",
            "b.out",
            "parent.recovery",
            "idle.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Idle));

    drop(machine);

    assert_eq!(take_drops(), ["drop.record"]);
}

// sotu[verify submachine.encapsulation]
#[test]
fn a_termination_inside_the_nested_child_leaves_no_state_in_any_field() {
    let mut machine = resumed_chain();

    let (result, trace) = send_with_drops(&mut machine, Event::Halt);

    assert!(matches!(result, Ok(Response::Terminated)), "{result:?}");
    assert_eq!(
        trace,
        ["leaf.event", "drop.leaf", "drop.middle", "drop.top"]
    );
    assert_eq!(machine.state(), None);
    assert_eq!(machine.dock_a.state(), None);
    assert_eq!(machine.dock_a.dock_a.state(), None);
    assert!(matches!(
        machine.termination(),
        Some(Termination::Terminated)
    ));
}

// sotu[verify submachine.encapsulation]
#[test]
fn a_termination_of_the_root_discards_the_nested_children_innermost_first_without_exit_behavior() {
    let mut machine = resumed_chain();

    let (result, trace) = send_with_drops(&mut machine, Event::Quit);

    assert!(matches!(result, Ok(Response::Terminated)), "{result:?}");
    // Each state below the root selects before the root does.
    assert_eq!(
        trace,
        [
            "leaf.event",
            "region.event",
            "a.event",
            "frame.event",
            "a.event",
            "drop.leaf",
            "drop.middle",
            "drop.top",
        ]
    );
    assert_eq!(machine.state(), None);
    assert_eq!(machine.dock_a.state(), None);
    assert_eq!(machine.dock_a.dock_a.state(), None);
}

// sotu[verify submachine.encapsulation]
#[test]
fn an_entry_clears_the_configuration_that_the_field_still_holds_before_it_enters_the_child() {
    let mut machine = Uninitialized::new(Root::default()).resume(State::Idle);

    // The field holds a configuration although its submachine state is not
    // active, as after a resume of the child alone.
    machine.dock_a = docked("drop.stale_middle", "drop.stale_leaf");

    let (result, trace) = send_with_drops(&mut machine, Event::ToA);

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    // The stale leaves drop after the entry of the submachine state, innermost
    // first. The child then runs its initial transition, which enters `Idle`.
    assert_eq!(
        trace,
        [
            "idle.event",
            "idle.exit",
            "to_a",
            "frame.entry",
            "a.entry",
            "drop.stale_leaf",
            "drop.stale_middle",
            "idle.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::DockA(None)));
    assert_eq!(machine.dock_a.state(), Some(&State::Idle));
    assert_eq!(machine.dock_a.dock_a.state(), None);
}
