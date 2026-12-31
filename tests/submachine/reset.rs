//! Tests of a reset of a generated root that runs a generated child, which runs
//! a generated child of its own.
//!
//! The history of the bay is one level below the yard, and the history of a
//! pump is two levels below it. A reset of the yard clears both. The scenarios
//! run in each combination of modes, with the same steps and the same expected
//! traces.

use super::rig::{init, reset, run};
use super::states::bay::{self, Command};
use super::states::pump::{self, Conflict, Step};
use super::states::yard::{Gate, Input, State, Yard};

// sotu[verify lifecycle.reset+1]
#[test]
fn a_reset_clears_the_history_at_each_depth_of_a_child_that_is_not_active() {
    let (mut machine, trace) = init(Yard::default());
    assert_eq!(trace, ["outside.entry"]);

    run(&mut machine, Input::Gate(Gate::Enter));
    run(&mut machine, Input::Command(Command::EnterA));
    run(&mut machine, Input::Step(Step));
    // The exit of the bay records `DockA` in `Group` and `Side` in `Region` of
    // the pump.
    let left = run(&mut machine, Input::Gate(Gate::Leave));

    assert_eq!(
        left,
        [
            "side.exit",
            "region.exit",
            "a.exit",
            "group.exit",
            "outside.entry"
        ]
    );

    let reset_trace = reset(&mut machine);

    assert_eq!(reset_trace, ["outside.entry"]);
    assert_eq!(machine.bay.state(), None);
    assert_eq!(machine.bay.dock_a.state(), None);

    run(&mut machine, Input::Gate(Gate::Enter));
    let recall = run(&mut machine, Input::Command(Command::ToGroupHistory));

    // Without the reset, the bay restores `DockA`.
    assert_eq!(
        recall,
        ["idle.event", "idle.exit", "to_group", "group.entry"]
    );
    assert_eq!(machine.bay.state(), Some(&bay::State::Held));

    run(&mut machine, Input::Command(Command::Leave));
    let enter = run(&mut machine, Input::Command(Command::EnterA));

    // Without the reset, the pump resumes in `Side` and does not enter `Leaf`.
    assert_eq!(
        enter,
        [
            "idle.event",
            "idle.exit",
            "entry_a",
            "group.entry",
            "a.entry",
            "child.initial",
            "region.entry",
            "leaf.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Inside));
    assert_eq!(machine.bay.dock_a.state(), Some(&pump::State::Leaf));
    // The reset keeps the data of the pump, which counted the first entry of
    // `Leaf`.
    assert_eq!(machine.bay.dock_a.entered, 2);
}

// sotu[verify lifecycle.reset+1]
#[test]
fn a_reset_clears_the_history_at_each_depth_of_the_active_child() {
    let (mut machine, _) = init(Yard::default());

    run(&mut machine, Input::Gate(Gate::Enter));
    run(&mut machine, Input::Command(Command::EnterA));
    run(&mut machine, Input::Step(Step));
    // The bay leaves `Group` and stays active. `Group` records `DockA`.
    run(&mut machine, Input::Command(Command::EnterB));
    run(&mut machine, Input::Step(Step));
    // The pump of `DockB` leaves `Region` and stays active in `Idle`.
    run(&mut machine, Input::Conflict(Conflict));

    assert_eq!(machine.bay.state(), Some(&bay::State::DockB));
    assert_eq!(machine.bay.dock_b.state(), Some(&pump::State::Idle));

    let reset_trace = reset(&mut machine);

    assert_eq!(reset_trace, ["outside.entry"]);
    assert_eq!(machine.bay.state(), None);
    assert_eq!(machine.bay.dock_b.state(), None);

    run(&mut machine, Input::Gate(Gate::Enter));
    let recall = run(&mut machine, Input::Command(Command::ToGroupHistory));

    assert_eq!(
        recall,
        ["idle.event", "idle.exit", "to_group", "group.entry"]
    );

    run(&mut machine, Input::Command(Command::Leave));
    let enter_b = run(&mut machine, Input::Command(Command::EnterB));
    let enter_a = run(&mut machine, Input::Command(Command::EnterA));

    // Without the reset, each pump resumes in `Side`.
    assert_eq!(
        enter_b,
        [
            "idle.event",
            "idle.exit",
            "entry_b",
            "b.entry",
            "child.initial",
            "region.entry",
            "leaf.entry",
        ]
    );
    assert_eq!(
        enter_a,
        [
            "b.event",
            "leaf.exit",
            "region.exit",
            "b.exit",
            "to_a",
            "group.entry",
            "a.entry",
            "child.initial",
            "region.entry",
            "leaf.entry",
        ]
    );
    assert_eq!(machine.bay.dock_a.state(), Some(&pump::State::Leaf));
}
