//! Reaching the initial target of a machine through [`sotu::Machine`] alone,
//! whatever the mode of the machine and whether or not a macro generated it.

mod common;

use common::bare::{Bare, BareState, Token};
use sotu::blocking::IntoStateMachineExt;
use sotu::prelude::*;

// MARK: Generated Machines

struct Lamp;

#[state_machine(initial = State::second())]
impl Lamp {
    #[state]
    fn first(&mut self) -> Outcome<State> {
        Handled
    }

    #[state]
    fn second(&mut self) -> Outcome<State> {
        Handled
    }
}

#[cfg(feature = "async")]
mod awaitable_lamp {
    use sotu::prelude::*;

    pub struct Lamp;

    #[state_machine(initial = State::second(), awaitable)]
    impl Lamp {
        #[state]
        fn first(&mut self) -> Outcome<State> {
            Handled
        }

        #[state]
        fn second(&mut self) -> Outcome<State> {
            Handled
        }
    }
}

// MARK: Tests

fn initial_leaf<M: sotu::Machine>() -> M::State {
    M::initial().into_leaf()
}

#[test]
fn generated_blocking_machine_reports_its_initial_leaf_through_machine() {
    assert!(matches!(initial_leaf::<Lamp>(), State::Second {}));
}

#[cfg(feature = "async")]
#[test]
fn generated_awaitable_machine_reports_its_initial_leaf_through_machine() {
    assert!(matches!(
        initial_leaf::<awaitable_lamp::Lamp>(),
        awaitable_lamp::State::Second {}
    ));
}

#[test]
fn hand_written_machine_starts_in_its_machine_initial_leaf() {
    let machine = Bare { log: Vec::new() }.uninitialized_state_machine();

    assert!(matches!(
        machine.state(),
        BareState::First { local: Token(0) }
    ));
}
