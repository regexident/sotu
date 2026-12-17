//! Tests of a child that ends the root machine while the parent enters it or
//! while the child recovers.

use sotu::{Failure, Response, Submachine, Termination};

use super::child::{self, Child, Input as ChildInput};
use super::parent::{Error, Input, Parent};
use super::{init, run, send};

#[test]
fn a_child_that_terminates_while_the_parent_enters_it_ends_the_root_machine() {
    let parent = Parent {
        dock_a: Submachine::new(Child {
            stop_on_completion: true,
            ..Child::default()
        }),
        ..Parent::default()
    };
    let (mut machine, _) = init(parent);

    let (result, trace) = send(&mut machine, Input::ToA);

    assert!(matches!(result, Ok(Response::Terminated)), "{result:?}");
    // No exit behavior runs. The submachine state has no configuration.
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
            "child.stop",
        ]
    );
    assert_eq!(machine.state(), None);
    assert!(!machine.is_poisoned());
    assert!(matches!(
        machine.termination(),
        Some(Termination::Terminated)
    ));
}

#[test]
fn a_child_that_recovers_into_terminate_ends_the_root_machine_and_reports_the_failure() {
    let parent = Parent {
        dock_a: Submachine::new(Child {
            recoverable: true,
            recover_to_terminate: true,
            ..Child::default()
        }),
        recoverable: true,
        ..Parent::default()
    };
    let (mut machine, _) = init(parent);

    run(&mut machine, Input::ToA);
    let (result, trace) = send(&mut machine, Input::A(ChildInput::Break));

    let Err(Failure::Execution(failed)) = result else {
        panic!("{result:?}");
    };

    assert_eq!(failed.error, Error::Child(child::Error::Effect));
    assert!(!failed.recovered);
    // The recovery function of the child runs, and the parent does not recover.
    assert_eq!(trace, ["leaf.event", "leaf.exit", "fail", "child.recovery"]);
    assert_eq!(machine.state(), None);
    assert!(!machine.is_poisoned());
    assert!(matches!(
        machine.termination(),
        Some(Termination::Terminated)
    ));
    assert_eq!(machine.seen, None);
}
