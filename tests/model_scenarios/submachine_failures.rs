//! The machine that recovers from a failing behavior in a submachine state.
//!
//! The innermost machine that selected the failing transition recovers. A
//! failure while the parent enters or exits the child is a failure of the
//! parent, also if the child has a recovery function.

use crate::dock::{A, Child, Dock, LEAVE, TO_A, a, child, event};
use crate::model::{Call, Configuration, Failure, Model, Response, Target, Termination};
use crate::rig::{completion, effect, entry, event as handler, exit};

/// Returns the model of `dock` whose `DockA` is active, with the child in
/// `Leaf`, and whose `fail` effect fails.
fn in_dock_a(dock: &Dock) -> Model {
    let mut model = dock.started_after(&[event(TO_A)]);

    model.arm(effect("fail"));

    model
}

/// Returns the configuration in which the states `parents` of the parent are
/// active, and the child of the last one is in the states `child`.
fn docked(parents: &[&'static str], child: &[&'static str]) -> Option<Configuration> {
    Some(Configuration::of(parents).with_inside(Configuration::of(child)))
}

// MARK: Failure in a transition of the child

#[test]
fn a_child_with_a_recovery_function_recovers_from_a_failure_in_its_own_transition() {
    let dock = Dock::new()
        .with_a(Child::new(A).recovering(Target::vertex("Idle")))
        .recovering();
    let mut model = in_dock_a(&dock);

    let step = model.handle(a(child::BREAK));

    assert_eq!(
        step.result,
        Err(Failure::Execution {
            error: effect("fail"),
            recovered: true
        })
    );
    // The submachine state stays active, and the parent does not recover.
    assert_eq!(
        step.trace,
        [
            handler("Leaf"),
            exit("Leaf"),
            effect("fail"),
            Call::recovery(),
            entry("Idle"),
        ]
    );
    assert_eq!(
        model.configuration().cloned(),
        docked(&["Group", "DockA"], &["Idle"])
    );
}

#[test]
fn a_child_that_recovers_into_a_final_state_completes_the_submachine_state() {
    let dock = Dock::new()
        .with_a(Child::new(A).recovering(Target::vertex("Done")))
        .recovering();
    let mut model = in_dock_a(&dock);

    let step = model.handle(a(child::BREAK));

    assert_eq!(
        step.result,
        Err(Failure::Execution {
            error: effect("fail"),
            recovered: true
        })
    );
    assert_eq!(
        step.trace,
        [
            handler("Leaf"),
            exit("Leaf"),
            effect("fail"),
            Call::recovery(),
            completion("DockA"),
            exit("DockA"),
            exit("Group"),
            effect("a.completed"),
            entry("Idle"),
        ]
    );
    assert_eq!(
        model.configuration().cloned(),
        Some(Configuration::of(&["Idle"]))
    );
}

#[test]
fn a_failure_in_the_completion_that_follows_a_recovery_of_the_child_poisons_the_machine() {
    // The recovery of the child ran already, so the recovery of the parent does
    // not run for the failure of the completion transition.
    let dock = Dock::new()
        .with_a(Child::new(A).recovering(Target::vertex("Done")))
        .recovering();
    let mut model = in_dock_a(&dock);

    model.arm(effect("a.completed"));

    let step = model.handle(a(child::BREAK));

    assert_eq!(
        step.result,
        Err(Failure::Execution {
            error: effect("a.completed"),
            recovered: false
        })
    );
    assert_eq!(
        step.trace,
        [
            handler("Leaf"),
            exit("Leaf"),
            effect("fail"),
            Call::recovery(),
            completion("DockA"),
            exit("DockA"),
            exit("Group"),
            effect("a.completed"),
        ]
    );
    assert_eq!(model.configuration(), None);
    assert!(model.is_poisoned());
}

#[test]
fn a_parent_recovers_from_a_failure_in_a_transition_of_a_child_without_recovery() {
    let mut model = in_dock_a(&Dock::new().recovering());

    let step = model.handle(a(child::BREAK));

    assert_eq!(
        step.result,
        Err(Failure::Execution {
            error: effect("fail"),
            recovered: true
        })
    );
    // The recovery drops the configuration and runs no exit behavior.
    assert_eq!(
        step.trace,
        [
            handler("Leaf"),
            exit("Leaf"),
            effect("fail"),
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
fn a_failure_in_a_transition_of_a_child_poisons_the_machine_if_no_machine_recovers() {
    let mut model = in_dock_a(&Dock::new());

    let step = model.handle(a(child::BREAK));

    assert_eq!(
        step.result,
        Err(Failure::Execution {
            error: effect("fail"),
            recovered: false
        })
    );
    assert_eq!(step.trace, [handler("Leaf"), exit("Leaf"), effect("fail")]);
    assert_eq!(model.configuration(), None);
    assert!(model.is_poisoned());
}

#[test]
fn a_child_that_recovers_into_terminate_ends_the_root_machine_and_reports_the_failure() {
    let dock = Dock::new()
        .with_a(Child::new(A).recovering(Target::terminate()))
        .recovering();
    let mut model = in_dock_a(&dock);

    let step = model.handle(a(child::BREAK));

    assert_eq!(
        step.result,
        Err(Failure::Execution {
            error: effect("fail"),
            recovered: false
        })
    );
    // The recovery function of the child runs, and the parent does not recover.
    assert_eq!(
        step.trace,
        [
            handler("Leaf"),
            exit("Leaf"),
            effect("fail"),
            Call::recovery()
        ]
    );
    assert_eq!(model.configuration(), None);
    assert!(!model.is_poisoned());
    assert_eq!(model.termination(), Some(Termination::Terminated));
}

#[test]
fn a_failing_recovery_of_the_child_leaves_the_failure_to_the_parent() {
    // The recovery target of the child is `Side`, and the entry of that state
    // fails. The child drops its states, and the recovery of the parent runs
    // for the last failure.
    let dock = Dock::new()
        .with_a(Child::new(A).recovering(Target::vertex("Side")))
        .recovering();
    let mut model = in_dock_a(&dock);

    model.arm(entry("Side"));

    let step = model.handle(a(child::BREAK));

    assert_eq!(
        step.result,
        Err(Failure::Execution {
            error: entry("Side"),
            recovered: true
        })
    );
    assert_eq!(
        step.trace,
        [
            handler("Leaf"),
            exit("Leaf"),
            effect("fail"),
            Call::recovery(),
            entry("Region"),
            entry("Side"),
            Call::recovery(),
            entry("Idle"),
        ]
    );
    assert_eq!(
        model.configuration().cloned(),
        Some(Configuration::of(&["Idle"]))
    );
}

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

    // The completion event is consumed: the next event does not raise it again.
    let next = model.handle(a(child::COMMON));

    assert_eq!(next.result, Ok(Response::Consumed));
    assert_eq!(next.trace, [handler("Leaf")]);
}

#[test]
fn a_failing_completion_function_after_a_transition_of_the_child_keeps_the_entered_leaf() {
    let dock = Dock::new().with_a(Child::new(A).with_side_completion());
    let mut model = dock.started_after(&[event(TO_A)]);

    model.arm(completion("Side"));

    let step = model.handle(a(child::STEP));

    assert_eq!(
        step.result,
        Err(Failure::Completion {
            error: completion("Side")
        })
    );
    assert_eq!(
        step.trace,
        [
            handler("Leaf"),
            exit("Leaf"),
            effect("child.step"),
            entry("Side"),
            completion("Side"),
        ]
    );
    assert_eq!(
        model.configuration().cloned(),
        docked(&["Group", "DockA"], &["Region", "Side"])
    );
    assert!(!model.is_poisoned());
    assert_eq!(model.termination(), None);

    let next = model.handle(a(child::COMMON));

    assert_eq!(next.result, Ok(Response::Consumed));
    assert_eq!(next.trace, [handler("Side"), handler("Region")]);
}
