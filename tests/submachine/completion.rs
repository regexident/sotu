//! Tests of what a generated parent does with the completion of a generated
//! child, and with the results of the entry of the child.
//!
//! The scenarios run in each combination of modes, with the same steps and the
//! same expected traces.

use sotu::{Response, Termination};

use super::rig::{init, send};
use super::states::signal::Command;
use super::states::washer::{Input, State, Washer};

/// The two targets that enter `Loading`, each with the command that selects it
/// and the effect of its transition: the variant of the state, and the result of
/// the function of the state.
const ENTRIES: [(Command, &str); 2] = [(Command::Load, "load"), (Command::Fill, "fill")];

#[test]
fn a_child_that_completes_while_the_parent_enters_it_completes_the_submachine_state_at_once() {
    for (command, effect) in ENTRIES {
        let mut washer = Washer::default();
        washer.door.seals = true;
        let (mut machine, _) = init(washer);

        let (result, trace) = send(&mut machine, Input::Command(command));

        assert!(matches!(result, Ok(Response::Transitioned)), "{result:?}");
        assert_eq!(
            trace,
            [
                "idle.event",
                "idle.exit",
                effect,
                "loading.entry",
                "closed.entry",
                "closed.completion",
                "closed.exit",
                "seal",
                "loading.completion",
                "loading.exit",
                "loading.completed",
                "idle.entry",
            ]
        );
        assert_eq!(machine.state(), Some(&State::Idle));
        assert_eq!(machine.door.state(), None);
    }
}

#[test]
fn a_child_that_terminates_while_the_parent_enters_it_ends_the_root_machine() {
    for (command, effect) in ENTRIES {
        let mut washer = Washer::default();
        washer.door.halts = true;
        let (mut machine, _) = init(washer);

        let (result, trace) = send(&mut machine, Input::Command(command));

        assert!(matches!(result, Ok(Response::Terminated)), "{result:?}");
        // No exit behavior runs.
        assert_eq!(
            trace,
            [
                "idle.event",
                "idle.exit",
                effect,
                "loading.entry",
                "closed.entry",
                "closed.completion",
                "halt",
            ]
        );
        assert_eq!(machine.state(), None);
        assert!(!machine.is_poisoned());
        assert!(matches!(
            machine.termination(),
            Some(Termination::Terminated)
        ));
    }
}
