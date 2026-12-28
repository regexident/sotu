//! Test of a generated machine whose composite states declare no completion
//! function.
//!
//! The macro generates no method `composite_completion` for such a machine, so
//! that the default method of the library answers when a region reaches its
//! final state. Each generated property fixture that has a final state in a
//! composite state also declares a completion function, so that the property
//! tests do not reach the default method.

#![cfg(feature = "macros")]
#![deny(warnings, missing_docs, clippy::all)]

use sotu::prelude::*;

mod job {
    use super::*;

    pub struct Finish;

    pub struct Job;

    #[state_machine(initial = CompositeState::Active)]
    impl Job {
        #[composite_state(initial = State::Working)]
        fn active() -> Outcome<Self> {
            Unhandled
        }

        #[state(parent = active)]
        fn working(event: &Finish) -> Outcome<Self> {
            let Finish = event;

            Transition(State::Done.into())
        }

        #[final_state(parent = active)]
        fn done() {}
    }
}

#[test]
fn composite_state_without_a_completion_function_stays_in_its_final_state() {
    let mut machine = job::Job.state_machine().init(&mut ());

    let response = machine.handle(job::Finish, &mut ());

    assert!(matches!(response, Ok(Response::Transitioned)));
    assert!(matches!(machine.state(), Some(job::State::Done)));
}
