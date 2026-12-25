//! Tests of a failure in a behavior of a generated child that a generated
//! parent exits.
//!
//! A failure while the parent exits the child is a failure of the parent, also
//! if the child has a recovery function. The scenarios run in each combination
//! of modes, with the same steps and the same expected traces.

use sotu::Failure;

use super::bay::{Bay, Command, Error, Input, State};
use super::pump;
use super::rig::{init, run, send};

// sotu[verify error.submachine]
#[test]
fn a_failing_exit_of_the_child_is_a_failure_of_the_parent_that_exits_it() {
    let mut bay = Bay::default();
    bay.dock_a.fail_exit = true;
    let (mut machine, _) = init(bay);

    run(&mut machine, Input::Command(Command::EnterA));
    let (result, trace) = send(&mut machine, Input::Command(Command::Leave));

    let Err(Failure::Execution(failed)) = result else {
        panic!("{result:?}");
    };

    assert_eq!(failed.error, Error::Pump(pump::Fault::Exit));
    assert!(failed.recovered);
    // The recovery function of the parent applies, and the one of the pump
    // does not, although the pump has one. The failure stops the exit: no
    // exit behavior of the pump, of the submachine state or of the composite
    // state runs after the failing one, and the effect does not run.
    assert_eq!(
        trace,
        [
            "a.event",
            "group.event",
            "leaf.exit",
            "parent.recovery",
            "idle.entry"
        ]
    );
    assert_eq!(machine.seen, Some(Error::Pump(pump::Fault::Exit)));
    assert_eq!(machine.state(), Some(&State::Idle));
    assert!(!machine.is_poisoned());
}
