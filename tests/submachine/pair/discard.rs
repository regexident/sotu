//! Scenarios of the drop of the configurations in the fields of the submachine
//! states.
//!
//! The machines are the parent, a parent as its child, and the child below
//! both. A state holds a marker, so the trace shows the order of the drops
//! between the behaviors. Only a hand-written machine can hold data in a
//! submachine state.

use sotu::blocking::{StateMachine, Uninitialized};
use sotu::{Response, Submachine};

use super::child::{Child, Event, Marker, State as ChildState, take_drops};
use super::parent::{Parent, State};
use crate::Trace;
use crate::steps_blocking::{Step, send};

/// The machine of these scenarios: a root parent, its child parent and the
/// child of that parent.
type Root = Parent<Parent<Child>>;

/// Returns the child parent in `DockA`, with its child in `Leaf`. The markers
/// of the two states write `dock` and `leaf` when they drop.
fn docked(dock: &'static str, leaf: &'static str) -> Submachine<Parent<Child>> {
    let child = Submachine::resume(Child, ChildState::Leaf(Some(Marker(leaf))));
    let parent = Parent {
        dock_a: child,
        ..Parent::default()
    };

    Submachine::resume(parent, State::DockA(Some(Marker(dock))))
}

/// Sends `event` to `machine` and returns the result with the trace of the
/// step, which ends with the drops after the last behavior.
fn send_with_drops(machine: &mut StateMachine<Root>, event: Event) -> Step<Root> {
    let (result, mut trace): (_, Trace) = send(machine, event);

    trace.append(&mut take_drops());

    (result, trace)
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
