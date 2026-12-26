//! Tests of a generated parent, child and grandchild that connect through
//! entry points and exit points.
//!
//! The scenarios run in each combination of modes, with the same steps and the
//! same expected traces.

use sotu::{Failure, Response, Termination};

use super::cell;
use super::rig::{init, run, send};
use super::shaft;
use super::tower::{Error, Input, State, Tower};
use crate::signal::{Hit, Lock, Press, Task};

/// Asserts that the tower holds the shaft in its slot while the cell is in
/// `leaf`. The arguments are the leaves of the three machines.
fn assert_holding(
    state: Option<&State>,
    shaft: Option<&shaft::State>,
    cell: Option<&cell::State>,
    leaf: cell::State,
) {
    assert_eq!(state, Some(&State::Hold));
    assert_eq!(shaft, Some(&shaft::State::Slot));
    assert_eq!(cell, Some(&leaf));
}

#[test]
fn an_entry_point_of_the_shaft_enters_the_cell_through_its_own_entry_point() {
    let (mut machine, _) = init(Tower::default());

    let (result, trace) = send(&mut machine, Input::Task(Task::EnterLow));

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    // The shaft starts at the target of its entry point function instead of its
    // initial state, and that target enters the cell through the entry point
    // `Deep`. The entry behavior of each submachine state runs before the entry
    // point effect of its child.
    assert_eq!(
        trace,
        [
            "idle.event",
            "enter.low",
            "base.entry",
            "hold.entry",
            "shaft.low",
            "well.entry",
            "slot.entry",
            "cell.deep",
            "deep.entry",
        ]
    );
    assert_holding(
        machine.state(),
        machine.shaft.state(),
        machine.shaft.cell.state(),
        cell::State::Deep,
    );
}

// sotu[verify submachine.continuation]
#[test]
fn an_exit_point_of_the_cell_runs_the_exits_and_the_effects_from_the_inside_to_the_outside() {
    let (mut machine, _) = init(Tower::default());

    run(&mut machine, Input::Task(Task::EnterLow));
    let (result, trace) = send(&mut machine, Input::Press(Press));

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    // The exits and the effects run from the inside to the outside: the cell
    // exits and its effect runs, then `Slot` exits and the effect of its
    // continuation runs, then `Hold` exits and the effect of its continuation
    // runs, and the target enters last.
    assert_eq!(
        trace,
        [
            "deep.event",
            "deep.exit",
            "cell.press",
            "slot.exit",
            "well.exit",
            "shaft.up",
            "hold.exit",
            "base.exit",
            "tower.done",
            "done.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Done));
    assert_eq!(machine.shaft.state(), None);
    assert_eq!(machine.shaft.cell.state(), None);
}

// sotu[verify submachine.continuation]
#[test]
fn a_completion_exit_point_of_the_cell_runs_the_exits_and_the_effects_from_the_inside_to_the_outside()
 {
    let (mut machine, _) = init(Tower::default());

    run(&mut machine, Input::Task(Task::EnterLow));
    let (result, trace) = send(&mut machine, Input::Lock(Lock));

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    // The cell moves to `Locked`, and its completion function answers the exit
    // point in the same step. The cell exits and its effect runs, then `Slot`
    // exits and the effect of its continuation runs, then `Hold` exits and the
    // effect of its continuation runs, and the target enters last.
    assert_eq!(
        trace,
        [
            "deep.event",
            "deep.exit",
            "locked.entry",
            "locked.completion",
            "locked.exit",
            "cell.lock",
            "slot.exit",
            "well.exit",
            "shaft.up",
            "hold.exit",
            "base.exit",
            "tower.done",
            "done.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Done));
    assert_eq!(machine.shaft.state(), None);
    assert_eq!(machine.shaft.cell.state(), None);
}

#[test]
fn a_shaft_that_the_tower_entered_by_default_reaches_the_cell_and_leaves_through_it() {
    let (mut machine, _) = init(Tower::default());

    let entered = run(&mut machine, Input::Task(Task::Enter));
    let descend = run(&mut machine, Input::Press(Press));

    // The shaft starts at its initial state. It enters the cell through the
    // default entry of the cell, so that the cell starts at its initial state.
    assert_eq!(entered, ["idle.event", "enter", "base.entry", "hold.entry"]);
    assert_eq!(
        descend,
        ["rest.event", "shaft.descend", "well.entry", "slot.entry"]
    );
    assert_holding(
        machine.state(),
        machine.shaft.state(),
        machine.shaft.cell.state(),
        cell::State::Start,
    );

    let (result, trace) = send(&mut machine, Input::Press(Press));

    assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
    assert_eq!(
        trace,
        [
            "start.event",
            "cell.start.press",
            "slot.exit",
            "well.exit",
            "shaft.up",
            "hold.exit",
            "base.exit",
            "tower.done",
            "done.entry",
        ]
    );
    assert_eq!(machine.state(), Some(&State::Done));
}

// sotu[verify error.selection]
#[test]
fn an_error_of_the_cell_converts_into_the_error_of_each_machine_above_it() {
    let (mut machine, _) = init(Tower::default());

    run(&mut machine, Input::Task(Task::EnterLow));
    let (result, trace) = send(&mut machine, Input::Hit(Hit));

    let Err(Failure::Selection { error, event }) = result else {
        panic!("{result:?}");
    };

    assert_eq!(
        error,
        Error::Shaft(shaft::Fault::Cell(cell::Cause)),
    );
    assert_eq!(event, Input::Hit(Hit));
    assert_eq!(trace, ["deep.event"]);
    assert_holding(
        machine.state(),
        machine.shaft.state(),
        machine.shaft.cell.state(),
        cell::State::Deep,
    );
}

// MARK: Failures of the lower machines

#[test]
fn a_failing_entry_point_effect_of_the_cell_fails_the_entry_of_each_submachine_state() {
    let mut tower = Tower::default();
    tower.shaft.cell.fail_effect = true;
    let (mut machine, _) = init(tower);

    let (result, trace) = send(&mut machine, Input::Task(Task::EnterLow));

    let Err(Failure::Execution(failed)) = result else {
        panic!("{result:?}");
    };

    // Each level converts the error into its own error type. No machine has a
    // recovery function.
    assert_eq!(failed.error, Error::Shaft(shaft::Fault::Cell(cell::Cause)));
    assert!(!failed.recovered);
    assert_eq!(
        trace,
        [
            "idle.event",
            "enter.low",
            "base.entry",
            "hold.entry",
            "shaft.low",
            "well.entry",
            "slot.entry",
            "cell.deep",
        ]
    );
    assert_eq!(machine.state(), None);
    assert!(machine.is_poisoned());
    assert_eq!(machine.shaft.state(), None);
}

/// The change that makes one behavior fail, the error that the tower reports
/// for it, and the trace of the step.
type Case<'a> = (fn(&mut Tower), shaft::Fault, &'a [&'a str]);

#[test]
fn a_failure_of_the_cell_or_of_the_shaft_after_an_exit_point_poisons_the_tower() {
    let exited = ["deep.event", "deep.exit"];
    let effect = ["deep.event", "deep.exit", "cell.press"];
    let slot = ["deep.event", "deep.exit", "cell.press", "slot.exit"];
    let shaft_effect = [
        "deep.event",
        "deep.exit",
        "cell.press",
        "slot.exit",
        "well.exit",
        "shaft.up",
    ];
    let cases: [Case; 4] = [
        (
            |tower| tower.shaft.cell.fail_exit = true,
            shaft::Fault::Cell(cell::Cause),
            &exited,
        ),
        (
            |tower| tower.shaft.cell.fail_effect = true,
            shaft::Fault::Cell(cell::Cause),
            &effect,
        ),
        (
            |tower| tower.shaft.fail_exit = true,
            shaft::Fault::Exit,
            &slot,
        ),
        (
            |tower| tower.shaft.fail_effect = true,
            shaft::Fault::Effect,
            &shaft_effect,
        ),
    ];

    for (make_fail, fault, expected) in cases {
        let (mut machine, _) = init(Tower::default());

        run(&mut machine, Input::Task(Task::EnterLow));
        make_fail(&mut machine);
        let (result, trace) = send(&mut machine, Input::Press(Press));

        let Err(Failure::Execution(failed)) = result else {
            panic!("{result:?}");
        };

        assert_eq!(failed.error, Error::Shaft(fault));
        assert!(!failed.recovered);
        assert_eq!(trace, expected);
        assert_eq!(machine.state(), None);
        assert!(machine.is_poisoned());
        assert_eq!(machine.shaft.state(), None);
        assert_eq!(machine.shaft.cell.state(), None);
    }
}

#[test]
fn a_failing_choice_of_the_shaft_is_a_failure_of_the_tower() {
    let mut tower = Tower::default();
    tower.shaft.cell.exit = cell::Exit::Check;
    let (mut machine, _) = init(tower);

    run(&mut machine, Input::Task(Task::EnterLow));
    let (result, trace) = send(&mut machine, Input::Press(Press));

    let Err(Failure::Execution(failed)) = result else {
        panic!("{result:?}");
    };

    // The choice is in `Well`, so that `Well` does not exit before it.
    assert_eq!(failed.error, Error::Shaft(shaft::Fault::Check));
    assert!(!failed.recovered);
    assert_eq!(
        trace,
        [
            "deep.event",
            "deep.exit",
            "cell.press",
            "slot.exit",
            "shaft.checked",
        ]
    );
    assert_eq!(machine.state(), None);
    assert!(machine.is_poisoned());
    assert_eq!(machine.shaft.state(), None);
}

// MARK: Terminate after an exit point

// uml[verify sm.pseudo.terminate-ends-machine]
// sotu[verify submachine.exit-terminate]
#[test]
fn a_continuation_of_the_shaft_that_terminates_exits_no_state_of_the_tower() {
    let mut tower = Tower::default();
    tower.shaft.cell.exit = cell::Exit::Halt;
    let (mut machine, _) = init(tower);

    run(&mut machine, Input::Task(Task::EnterLow));
    let (result, trace) = send(&mut machine, Input::Press(Press));

    assert!(matches!(result, Ok(Response::Terminated)), "{result:?}");
    // The shaft ends the root machine, so the continuation of `Hold` maps
    // nothing. Neither `Well`, `Hold` nor `Base` exits.
    assert_eq!(
        trace,
        [
            "deep.event",
            "deep.exit",
            "cell.press",
            "slot.exit",
            "shaft.halt",
        ]
    );
    assert_eq!(machine.state(), None);
    assert!(!machine.is_poisoned());
    assert!(matches!(
        machine.termination(),
        Some(Termination::Terminated)
    ));
    assert_eq!(machine.shaft.state(), None);
    assert_eq!(machine.shaft.cell.state(), None);
}

// uml[verify sm.pseudo.terminate-ends-machine]
// sotu[verify submachine.exit-terminate]
#[test]
fn a_continuation_of_the_tower_that_terminates_runs_after_each_submachine_state_exited() {
    let mut tower = Tower::default();
    tower.shaft.cell.exit = cell::Exit::Sink;
    let (mut machine, _) = init(tower);

    run(&mut machine, Input::Task(Task::EnterLow));
    let (result, trace) = send(&mut machine, Input::Press(Press));

    assert!(matches!(result, Ok(Response::Terminated)), "{result:?}");
    // The shaft leaves through an exit point, so `Well` exits. The tower ends in
    // the terminate pseudostate, so `Base` does not exit.
    assert_eq!(
        trace,
        [
            "deep.event",
            "deep.exit",
            "cell.press",
            "slot.exit",
            "well.exit",
            "shaft.sink",
            "hold.exit",
            "tower.halt",
        ]
    );
    assert_eq!(machine.state(), None);
    assert!(!machine.is_poisoned());
    assert!(matches!(
        machine.termination(),
        Some(Termination::Terminated)
    ));
    assert_eq!(machine.shaft.state(), None);
    assert_eq!(machine.shaft.cell.state(), None);
}
