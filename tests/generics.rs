//! Tests of machines with lifetime and type parameters, generated and written
//! by hand with the blocking engine.
//!
//! The crate denies warnings, missing documentation, the default lints of
//! clippy and elided lifetimes in paths. The last one makes a type that is
//! named without arguments in this file prove that it declares no lifetime. No
//! machine and no hand-written item in this file has a `'static` bound, so the
//! traits of the library cannot require one.

#![cfg(feature = "macros")]
#![deny(warnings, missing_docs, clippy::all, elided_lifetimes_in_paths)]

use core::fmt::Debug;

use sotu::blocking::{Behavior, StateMachine};
use sotu::prelude::*;

/// The response and the active state after each event, as the tests compare
/// them.
type Trace = Vec<(&'static str, String)>;

/// Returns one entry of a trace.
fn step(response: &'static str, state: &str) -> (&'static str, String) {
    (response, state.to_owned())
}

/// Sends `events` to `machine` and returns the response and the `Debug` text of
/// the state after each one.
fn drive<M>(
    machine: &mut StateMachine<M>,
    context: &mut M::Context<'_, '_>,
    events: &[M::Event],
) -> Trace
where
    M: Behavior<Error = Never>,
    M::Event: Copy,
    M::State: Debug,
{
    let mut trace = Vec::new();

    for event in events {
        let response = match machine.handle(*event, context) {
            Ok(Response::Consumed) => "Consumed",
            Ok(Response::Transitioned) => "Transitioned",
            Ok(Response::Discarded) => "Discarded",
            Ok(Response::Deferred(_)) => "Deferred",
            Ok(Response::Terminated) => "Terminated",
            Err(_) => "Failed",
        };

        trace.push((
            response,
            machine
                .state()
                .map_or_else(|| "None".to_owned(), |state| format!("{state:?}")),
        ));
    }

    trace
}

// MARK: Borrowed buffer

/// The events of the scanners.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Input {
    /// Keeps the first characters of the buffer, or of the slice that the
    /// scanner holds.
    Take(usize),
    /// Stores the length of the buffer.
    Measure,
    /// Returns to the state without data.
    Reset,
}

/// The events that the tests send to each scanner.
const SCANNER_EVENTS: [Input; 8] = [
    Input::Take(5),
    Input::Take(3),
    Input::Measure,
    Input::Reset,
    Input::Measure,
    Input::Measure,
    Input::Take(1),
    Input::Reset,
];

/// A scanner that borrows its buffer for `'a`. Its state `holding` has data
/// that mentions `'a`, and its state `counting` has data that does not.
mod scanner {
    use super::*;

    pub struct Scanner<'a> {
        pub buffer: &'a str,
        pub released: Vec<&'a str>,
    }

    #[state_machine(initial = State::Idle, event = Input, derive(Debug))]
    impl<'a> Scanner<'a> {
        #[state]
        fn idle(&mut self, event: &Input) -> Outcome<Self> {
            match event {
                Input::Take(length) => {
                    let buffer: &'a str = self.buffer;

                    Transition(
                        State::Holding {
                            word: &buffer[..*length],
                        }
                        .into(),
                    )
                }
                Input::Measure => Transition(
                    State::Counting {
                        count: self.buffer.len(),
                    }
                    .into(),
                ),
                Input::Reset => Unhandled,
            }
        }

        #[state(exit = release)]
        fn holding(event: &Input, word: &mut &'a str) -> Outcome<Self> {
            match event {
                Input::Take(length) => {
                    let current: &'a str = word;

                    *word = &current[..*length];

                    Handled
                }
                Input::Reset => Transition(State::Idle.into()),
                Input::Measure => Unhandled,
            }
        }

        #[state]
        fn counting(&self, event: &Input, count: &mut usize) -> Outcome<Self> {
            match event {
                Input::Measure => {
                    *count += self.buffer.len();

                    Handled
                }
                Input::Reset => Transition(State::Idle.into()),
                Input::Take(_) => Unhandled,
            }
        }

        fn release(&mut self, word: &&'a str) {
            self.released.push(word);
        }
    }
}

// The slices that the scanners keep point into one buffer that outlives them.
#[test]
fn machine_that_borrows_a_buffer_stores_slices_of_it_in_its_state_and_in_itself() {
    let text = String::from("hello world");
    let mut machine = scanner::Scanner {
        buffer: &text,
        released: Vec::new(),
    }
    .state_machine()
    .init(&mut ());

    let trace = drive(&mut machine, &mut (), &SCANNER_EVENTS);

    assert_eq!(
        trace,
        vec![
            step("Transitioned", "Holding { word: \"hello\" }"),
            step("Consumed", "Holding { word: \"hel\" }"),
            step("Discarded", "Holding { word: \"hel\" }"),
            step("Transitioned", "Idle"),
            step("Transitioned", "Counting { count: 11 }"),
            step("Consumed", "Counting { count: 22 }"),
            step("Discarded", "Counting { count: 22 }"),
            step("Transitioned", "Idle"),
        ]
    );
    assert_eq!(machine.released, ["hel"]);
}
