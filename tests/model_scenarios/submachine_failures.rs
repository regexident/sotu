//! The machine that recovers from a failing behavior in a submachine state.
//!
//! The innermost machine that selected the failing transition recovers. A
//! failure while the parent enters or exits the child is a failure of the
//! parent, also if the child has a recovery function.

use crate::dock::{A, Child, Dock, LEAVE, TO_A, event};
use crate::model::{Call, Configuration, Failure, Target};
use crate::rig::{completion, effect, entry, event as handler, exit};

// MARK: Failure while the parent enters or exits the child

#[test]
fn a_failing_entry_of_the_child_is_a_failure_of_the_parent_that_enters_it() {
    // The child has a recovery function, and it does not run: the parent
    // recovers.
    let dock = Dock::new()
        .with_a(Child::new(A).recovering(Target::vertex("Idle")))
        .recovering();
    let mut model = dock.started();

    model.arm(entry("Leaf"));

    let step = model.handle(event(TO_A));

    assert_eq!(
        step.result,
        Err(Failure::Execution {
            error: entry("Leaf"),
            recovered: true
        })
    );
    assert_eq!(
        step.trace,
        [
            handler("Idle"),
            exit("Idle"),
            effect("to_a"),
            entry("Group"),
            entry("DockA"),
            effect("child.initial"),
            entry("Region"),
            entry("Leaf"),
            Call::recovery(),
            entry("Idle"),
        ]
    );
    assert_eq!(
        model.configuration().cloned(),
        Some(Configuration::of(&["Idle"]))
    );
}

#[test]
fn a_failing_exit_of_the_child_is_a_failure_of_the_parent_that_exits_it() {
    let dock = Dock::new()
        .with_a(Child::new(A).recovering(Target::vertex("Idle")))
        .recovering();
    let mut model = dock.started_after(&[event(TO_A)]);

    model.arm(exit("Leaf"));

    let step = model.handle(event(LEAVE));

    assert_eq!(
        step.result,
        Err(Failure::Execution {
            error: exit("Leaf"),
            recovered: true
        })
    );
    assert_eq!(
        step.trace,
        [
            handler("DockA"),
            handler("Group"),
            exit("Leaf"),
            Call::recovery(),
            entry("Idle"),
        ]
    );
    assert_eq!(
        model.configuration().cloned(),
        Some(Configuration::of(&["Idle"]))
    );
}

// MARK: Failure in a completion function of the child

#[test]
fn a_failing_completion_function_while_the_parent_enters_the_child_keeps_the_entered_leaf() {
    let dock = Dock::new().with_a(Child::new(A).with_leaf_completion());
    let mut model = dock.started();

    model.arm(completion("Leaf"));

    let step = model.handle(event(TO_A));

    assert_eq!(
        step.result,
        Err(Failure::Completion {
            error: completion("Leaf")
        })
    );
    assert_eq!(
        step.trace,
        [
            handler("Idle"),
            exit("Idle"),
            effect("to_a"),
            entry("Group"),
            entry("DockA"),
            effect("child.initial"),
            entry("Region"),
            entry("Leaf"),
            completion("Leaf"),
        ]
    );
    assert_eq!(
        model.configuration().cloned(),
        Some(
            Configuration::of(&["Group", "DockA"])
                .with_inside(Configuration::of(&["Region", "Leaf"]))
        )
    );
    assert!(!model.is_poisoned());
    assert_eq!(model.termination(), None);
}
