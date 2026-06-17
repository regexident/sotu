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

use sotu::blocking::{Behavior, StateMachine, Uninitialized};
use sotu::prelude::*;
use sotu::{StateKind, StateNode};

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

/// The scanner that the macro is expected to generate, written by hand.
mod scanner_by_hand {
    use super::*;

    pub struct Scanner<'a> {
        pub buffer: &'a str,
        pub released: Vec<&'a str>,
    }

    #[derive(Debug)]
    pub enum State<'a> {
        Idle,
        Holding { word: &'a str },
        Counting { count: usize },
    }

    impl<'a> Scanner<'a> {
        fn idle(&mut self, event: &Input) -> Outcome<Self> {
            match event {
                Input::Take(length) => {
                    let buffer: &'a str = self.buffer;

                    Transition(Target::state(State::Holding {
                        word: &buffer[..*length],
                    }))
                }
                Input::Measure => Transition(Target::state(State::Counting {
                    count: self.buffer.len(),
                })),
                Input::Reset => Unhandled,
            }
        }

        fn holding(event: &Input, word: &mut &'a str) -> Outcome<Self> {
            match event {
                Input::Take(length) => {
                    let current: &'a str = word;

                    *word = &current[..*length];

                    Handled
                }
                Input::Reset => Transition(Target::state(State::Idle)),
                Input::Measure => Unhandled,
            }
        }

        fn counting(&self, event: &Input, count: &mut usize) -> Outcome<Self> {
            match event {
                Input::Measure => {
                    *count += self.buffer.len();

                    Handled
                }
                Input::Reset => Transition(Target::state(State::Idle)),
                Input::Take(_) => Unhandled,
            }
        }

        fn release(&mut self, word: &&'a str) {
            self.released.push(word);
        }
    }

    impl<'a> Machine for Scanner<'a> {
        type State = State<'a>;
        type CompositeState = Never;
        type Choice = Never;
        type SubmachineEntry = Never;
        type History = ();
        type Event = Input;
        type Context<'ctx, 'data: 'ctx> = ();
        type Effect = ();
        type Error = Never;
        type EntryPoint = Never;
        type ExitPoint = Never;

        fn initial() -> Target<Self> {
            Target::state(State::Idle)
        }

        fn entry_point(entry_point: Never) -> Target<Self> {
            match entry_point {}
        }

        fn choice_parent(choice: &Never) -> Option<Never> {
            match *choice {}
        }
    }

    impl<'a> StateNode<Scanner<'a>> for State<'a> {
        fn parent(&self) -> Option<Never> {
            None
        }

        fn kind(&self) -> StateKind {
            StateKind::Simple
        }
    }

    impl<'a> Behavior for Scanner<'a> {
        fn state_event(
            &mut self,
            state: &mut State<'a>,
            event: &Input,
            _context: &mut (),
        ) -> Result<Outcome<Self>, Never> {
            match state {
                State::Idle => Ok(self.idle(event)),
                State::Holding { word } => Ok(Self::holding(event, word)),
                State::Counting { count } => Ok(self.counting(event, count)),
            }
        }

        fn composite_event(
            &mut self,
            composite: Never,
            _event: &Input,
            _context: &mut (),
        ) -> Result<Outcome<Self>, Never> {
            match composite {}
        }

        fn state_exit(&mut self, state: &mut State<'a>, _context: &mut ()) -> Result<(), Never> {
            if let State::Holding { word } = state {
                self.release(word);
            }

            Ok(())
        }

        fn effect(&mut self, _effect: (), _context: &mut ()) -> Result<(), Never> {
            Ok(())
        }
    }
}

#[test]
fn hand_written_machine_that_borrows_a_buffer_has_the_trace_of_the_generated_machine() {
    let text = String::from("hello world");
    let mut by_hand = Uninitialized::new(scanner_by_hand::Scanner {
        buffer: &text,
        released: Vec::new(),
    })
    .init(&mut ());

    let trace = drive(&mut by_hand, &mut (), &SCANNER_EVENTS);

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
    assert_eq!(by_hand.released, ["hel"]);
}

// MARK: Type parameter

/// The device that a machine drives.
pub trait Driver {
    /// The values that the device reads.
    type Sample: Copy + Debug;

    /// Turns the device on.
    fn power_on(&mut self);

    /// Reads one value from the device.
    fn read(&mut self) -> Self::Sample;
}

/// A device that counts its power-ups and reads the numbers 10, 11 and so on.
#[derive(Debug)]
pub struct Counting {
    power_ons: u32,
    next: u8,
}

impl Counting {
    /// Returns a device that has not been turned on.
    const fn new() -> Self {
        Self {
            power_ons: 0,
            next: 10,
        }
    }
}

impl Driver for Counting {
    type Sample = u8;

    fn power_on(&mut self) {
        self.power_ons += 1;
    }

    fn read(&mut self) -> u8 {
        let sample = self.next;

        self.next += 1;

        sample
    }
}

/// The events of the machines that drive a device.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Command {
    /// Moves from `Off` to `Ready`.
    PowerOn,
    /// Reads a value in `Ready` or in `Reading`.
    Sample,
    /// Moves one step back.
    Back,
}

/// The events that the tests send to each sensor.
const SENSOR_COMMANDS: [Command; 7] = [
    Command::Sample,
    Command::PowerOn,
    Command::Sample,
    Command::Sample,
    Command::Back,
    Command::Back,
    Command::PowerOn,
];

/// A sensor over a type parameter with a bound. Its entry behavior calls a
/// method of the device, and its state `reading` has data whose type is an
/// associated type of the parameter.
mod sensor {
    use super::*;

    pub struct Sensor<D> {
        pub driver: D,
    }

    #[state_machine(initial = State::Off, event = command: Command, derive(Debug))]
    impl<D: Driver> Sensor<D> {
        #[state]
        fn off(command: &Command) -> Outcome<Self> {
            match command {
                Command::PowerOn => Transition(State::Ready.into()),
                Command::Sample | Command::Back => Unhandled,
            }
        }

        #[state(entry = power_up)]
        fn ready(&mut self, command: &Command) -> Outcome<Self> {
            match command {
                Command::Sample => Transition(
                    State::Reading {
                        sample: self.driver.read(),
                    }
                    .into(),
                ),
                Command::Back => Transition(State::Off.into()),
                Command::PowerOn => Unhandled,
            }
        }

        #[state]
        fn reading(&mut self, command: &Command, sample: &mut D::Sample) -> Outcome<Self> {
            match command {
                Command::Sample => {
                    *sample = self.driver.read();

                    Handled
                }
                Command::Back => Transition(State::Ready.into()),
                Command::PowerOn => Unhandled,
            }
        }

        fn power_up(&mut self) {
            self.driver.power_on();
        }
    }
}

/// The trace that both sensors have.
fn expected_sensor_trace() -> Trace {
    vec![
        step("Discarded", "Off"),
        step("Transitioned", "Ready"),
        step("Transitioned", "Reading { sample: 10 }"),
        step("Consumed", "Reading { sample: 11 }"),
        step("Transitioned", "Ready"),
        step("Transitioned", "Off"),
        step("Transitioned", "Ready"),
    ]
}

#[test]
fn machine_over_a_type_parameter_calls_a_method_of_the_parameter_in_its_entry_behavior() {
    let mut machine = sensor::Sensor {
        driver: Counting::new(),
    }
    .state_machine()
    .init(&mut ());

    let trace = drive(&mut machine, &mut (), &SENSOR_COMMANDS);

    assert_eq!(trace, expected_sensor_trace());
    // The entry behavior of `Ready` ran at the first, the second and the third
    // entry into the state.
    assert_eq!(machine.driver.power_ons, 3);
    assert_eq!(machine.driver.next, 12);
}

/// The sensor that the macro is expected to generate, written by hand.
mod sensor_by_hand {
    use super::*;

    pub struct Sensor<D> {
        pub driver: D,
    }

    #[derive(Debug)]
    pub enum State<D: Driver> {
        Off,
        Ready,
        Reading { sample: D::Sample },
    }

    impl<D: Driver> Sensor<D> {
        fn off(command: &Command) -> Outcome<Self> {
            match command {
                Command::PowerOn => Transition(Target::state(State::Ready)),
                Command::Sample | Command::Back => Unhandled,
            }
        }

        fn ready(&mut self, command: &Command) -> Outcome<Self> {
            match command {
                Command::Sample => Transition(Target::state(State::Reading {
                    sample: self.driver.read(),
                })),
                Command::Back => Transition(Target::state(State::Off)),
                Command::PowerOn => Unhandled,
            }
        }

        fn reading(&mut self, command: &Command, sample: &mut D::Sample) -> Outcome<Self> {
            match command {
                Command::Sample => {
                    *sample = self.driver.read();

                    Handled
                }
                Command::Back => Transition(Target::state(State::Ready)),
                Command::PowerOn => Unhandled,
            }
        }

        fn power_up(&mut self) {
            self.driver.power_on();
        }
    }

    impl<D: Driver> Machine for Sensor<D> {
        type State = State<D>;
        type CompositeState = Never;
        type Choice = Never;
        type SubmachineEntry = Never;
        type History = ();
        type Event = Command;
        type Context<'ctx, 'data: 'ctx> = ();
        type Effect = ();
        type Error = Never;
        type EntryPoint = Never;
        type ExitPoint = Never;

        fn initial() -> Target<Self> {
            Target::state(State::Off)
        }

        fn entry_point(entry_point: Never) -> Target<Self> {
            match entry_point {}
        }

        fn choice_parent(choice: &Never) -> Option<Never> {
            match *choice {}
        }
    }

    impl<D: Driver> StateNode<Sensor<D>> for State<D> {
        fn parent(&self) -> Option<Never> {
            None
        }

        fn kind(&self) -> StateKind {
            StateKind::Simple
        }
    }

    impl<D: Driver> Behavior for Sensor<D> {
        fn state_event(
            &mut self,
            state: &mut State<D>,
            event: &Command,
            _context: &mut (),
        ) -> Result<Outcome<Self>, Never> {
            match state {
                State::Off => Ok(Self::off(event)),
                State::Ready => Ok(self.ready(event)),
                State::Reading { sample } => Ok(self.reading(event, sample)),
            }
        }

        fn composite_event(
            &mut self,
            composite: Never,
            _event: &Command,
            _context: &mut (),
        ) -> Result<Outcome<Self>, Never> {
            match composite {}
        }

        fn state_entry(&mut self, state: &mut State<D>, _context: &mut ()) -> Result<(), Never> {
            if let State::Ready = state {
                self.power_up();
            }

            Ok(())
        }

        fn effect(&mut self, _effect: (), _context: &mut ()) -> Result<(), Never> {
            Ok(())
        }
    }
}

#[test]
fn hand_written_machine_over_a_type_parameter_has_the_trace_of_the_generated_machine() {
    let mut by_hand = Uninitialized::new(sensor_by_hand::Sensor {
        driver: Counting::new(),
    })
    .init(&mut ());

    let trace = drive(&mut by_hand, &mut (), &SENSOR_COMMANDS);

    assert_eq!(trace, expected_sensor_trace());
    assert_eq!(by_hand.driver.power_ons, 3);
    assert_eq!(by_hand.driver.next, 12);
}

// MARK: State without parameters

/// A machine over a lifetime and a type parameter whose states have no data.
/// Its `State` type declares no parameter, so the functions below name it
/// without arguments. The crate denies elided lifetimes in paths, which makes
/// the compiler reject the name if `State` had a lifetime parameter.
mod gate {
    use super::*;

    pub struct Gate<'a, D> {
        pub name: &'a str,
        pub driver: D,
        pub entered: Vec<&'a str>,
    }

    #[state_machine(initial = State::Closed, event = command: Command)]
    impl<'a, D: Driver> Gate<'a, D> {
        #[state]
        fn closed(command: &Command) -> Outcome<Self> {
            match command {
                Command::PowerOn => Transition(State::Open.into()),
                Command::Sample | Command::Back => Unhandled,
            }
        }

        #[state(entry = enter)]
        fn open(command: &Command) -> Outcome<Self> {
            match command {
                Command::Back => Transition(State::Closed.into()),
                Command::PowerOn | Command::Sample => Unhandled,
            }
        }

        fn enter(&mut self) {
            self.driver.power_on();
            self.entered.push(self.name);
        }
    }

    pub fn name_of(state: &State) -> &'static str {
        match state {
            State::Closed => "Closed",
            State::Open => "Open",
        }
    }
}

#[test]
fn state_of_a_generic_machine_whose_fields_name_no_parameter_has_no_parameters() {
    let mut machine = gate::Gate {
        name: "front door",
        driver: Counting::new(),
        entered: Vec::new(),
    }
    .state_machine()
    .init(&mut ());

    assert_eq!(
        gate::name_of(machine.state().expect("the gate is active")),
        "Closed"
    );

    let response = machine.handle(Command::PowerOn, &mut ());

    assert!(matches!(response, Ok(Response::Transitioned)));
    assert_eq!(
        gate::name_of(machine.state().expect("the gate is active")),
        "Open"
    );
    assert_eq!(machine.entered, ["front door"]);
    assert_eq!(machine.driver.power_ons, 1);
}
