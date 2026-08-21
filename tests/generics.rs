//! Tests of machines with lifetime and type parameters, generated and written
//! by hand, with the blocking engine and with the awaitable engine.
//!
//! The crate denies warnings, missing documentation, the default lints of
//! clippy and elided lifetimes in paths. The last one makes a type that is
//! named without arguments in this file prove that it declares no lifetime. No
//! machine and no hand-written item in this file has a `'static` bound, so the
//! traits of the library cannot require one.

#![cfg(feature = "macros")]
#![deny(warnings, missing_docs, clippy::all, elided_lifetimes_in_paths)]

use core::fmt::Debug;
use core::future::Future;
use core::pin::{Pin, pin};
use core::task::{Context as TaskContext, Poll, Waker};

use sotu::blocking::{Behavior, StateMachine, Uninitialized};
use sotu::prelude::*;
use sotu::{StateKind, StateNode, awaitable};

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

        fn choice(&mut self, choice: Never, _context: &mut ()) -> Result<Target<Self>, Never> {
            match choice {}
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

        fn choice(&mut self, choice: Never, _context: &mut ()) -> Result<Target<Self>, Never> {
            match choice {}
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

// MARK: Hierarchy, final state and exit point

/// The events of the rig.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Step {
    /// Reads a value in `Working`.
    Read,
    /// Moves from `Working` to the final state `Done`.
    Finish,
    /// Leaves `Session` through the exit point `Aborted`.
    Abort,
}

/// The effect of the transitions out of `Session`: a note with a borrowed text.
pub enum Note<'a> {
    /// The label of the rig that ended.
    Label(&'a str),
}

/// The ways in which the rig ends. `Finished` holds a value that the device
/// reads.
pub enum Exit<S> {
    /// The completion function of `Session` took the transition.
    Finished(S),
    /// The handler of `Session` took the transition.
    Aborted,
}

/// A rig over a lifetime and a bounded type parameter, with a composite state
/// that has a final state, an effect that mentions the lifetime and an exit
/// point that mentions the type parameter.
///
/// ```plain
/// Session
///   Working
///   Done (final)
/// ```
mod rig {
    use super::*;

    pub struct Rig<'a, D> {
        pub label: &'a str,
        pub driver: D,
        pub log: Vec<&'a str>,
    }

    #[state_machine(
        initial = CompositeState::Session,
        event = step: Step,
        effect = Note<'a>,
        exit_point = Exit<D::Sample>,
        derive(Debug),
    )]
    impl<'a, D> Rig<'a, D>
    where
        D: Driver,
    {
        #[composite_state(
            initial = State::Working { readings: Vec::new() },
            entry = open,
            exit = close,
            completion = settle,
        )]
        fn session(&self, step: &Step) -> Outcome<Self> {
            match step {
                Step::Abort => {
                    Transition(Target::exit(Exit::Aborted).with(Note::Label(self.label)))
                }
                Step::Read | Step::Finish => Unhandled,
            }
        }

        #[state(parent = session)]
        fn working(&mut self, step: &Step, readings: &mut Vec<D::Sample>) -> Outcome<Self> {
            match step {
                Step::Read => {
                    readings.push(self.driver.read());

                    Handled
                }
                Step::Finish => Transition(State::Done.into()),
                Step::Abort => Unhandled,
            }
        }

        #[final_state(parent = session)]
        fn done() {}

        fn open(&mut self) {
            self.log.push("open session");
        }

        fn close(&mut self) {
            self.log.push("close session");
        }

        fn settle(&mut self) -> Outcome<Self> {
            let sample = self.driver.read();

            self.log.push("settle session");

            Transition(Target::exit(Exit::Finished(sample)).with(Note::Label(self.label)))
        }

        #[effect]
        fn apply(&mut self, note: Note<'a>) {
            let Note::Label(label) = note;

            self.log.push(label);
        }
    }

    pub fn name_of(composite: &CompositeState) -> &'static str {
        match composite {
            CompositeState::Session => "Session",
        }
    }
}

#[test]
fn generic_machine_that_completes_through_a_final_state_ends_through_its_exit_point() {
    let label = String::from("rig one");
    let mut machine = rig::Rig {
        label: &label,
        driver: Counting::new(),
        log: Vec::new(),
    }
    .state_machine()
    .init(&mut ());

    let trace = drive(
        &mut machine,
        &mut (),
        &[Step::Read, Step::Read, Step::Finish],
    );

    assert_eq!(
        trace,
        vec![
            step("Consumed", "Working { readings: [10] }"),
            step("Consumed", "Working { readings: [10, 11] }"),
            step("Terminated", "None"),
        ]
    );
    assert_eq!(
        machine.log,
        ["open session", "settle session", "close session", "rig one"]
    );
    assert!(matches!(
        machine.termination(),
        Some(Termination::Exited(Exit::Finished(12)))
    ));
}

#[test]
fn generic_machine_whose_composite_state_handles_an_event_ends_through_the_other_exit_point() {
    let label = String::from("rig two");
    let mut machine = rig::Rig {
        label: &label,
        driver: Counting::new(),
        log: Vec::new(),
    }
    .state_machine()
    .init(&mut ());

    let trace = drive(&mut machine, &mut (), &[Step::Read, Step::Abort]);

    assert_eq!(
        trace,
        vec![
            step("Consumed", "Working { readings: [10] }"),
            step("Terminated", "None"),
        ]
    );
    assert_eq!(machine.log, ["open session", "close session", "rig two"]);
    assert!(matches!(
        machine.termination(),
        Some(Termination::Exited(Exit::Aborted))
    ));
}

// The composite state carries no data, so the functions that name its type
// without arguments compile in a machine that has a lifetime and a type
// parameter, and the final state reports its kind and its parent through the
// generic `State`.
#[test]
fn composite_state_and_final_state_of_a_generic_machine_report_their_structure() {
    use rig::{CompositeState, State};

    assert_eq!(rig::name_of(&CompositeState::Session), "Session");

    let working = State::<Counting>::Working {
        readings: Vec::new(),
    };
    let done = State::<Counting>::Done;

    assert_eq!(working.kind(), StateKind::Simple);
    assert_eq!(done.kind(), StateKind::Final);
    assert_eq!(working.parent(), Some(CompositeState::Session));
    assert_eq!(done.parent(), Some(CompositeState::Session));
}

// MARK: Awaitable support

/// A future that returns `Pending` once and then completes.
struct Pause(bool);

impl Future for Pause {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, context: &mut TaskContext<'_>) -> Poll<()> {
        if self.0 {
            return Poll::Ready(());
        }

        self.0 = true;
        context.waker().wake_by_ref();

        Poll::Pending
    }
}

/// Returns a future that suspends the function that awaits it once.
fn pause() -> Pause {
    Pause(false)
}

/// Polls `future` until it completes and returns its output.
fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = TaskContext::from_waker(Waker::noop());

    loop {
        if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
            return output;
        }
    }
}

/// Sends `events` to an awaitable `machine` and returns the response and the
/// `Debug` text of the state after each one, as `drive` does for a blocking
/// machine.
async fn drive_awaitable<M>(
    machine: &mut awaitable::StateMachine<M>,
    context: &mut M::Context<'_, '_>,
    events: &[M::Event],
) -> Trace
where
    M: awaitable::Behavior<Error = Never>,
    M::Event: Copy,
    M::State: Debug,
{
    let mut trace = Vec::new();

    for event in events {
        let response = match machine.handle(*event, context).await {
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

// MARK: Awaitable borrowed buffer

/// The trace that both awaitable scanners have. It is the trace of the
/// blocking scanners.
fn expected_scanner_trace() -> Trace {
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
}

/// The scanner of `scanner`, whose exit behavior is an `async fn` that suspends.
mod scanner_awaitable {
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

        async fn release(&mut self, word: &&'a str) {
            self.released.push(word);
            pause().await;
        }
    }
}

#[test]
fn awaitable_machine_that_borrows_a_buffer_stores_slices_of_it_in_its_state_and_in_itself() {
    let text = String::from("hello world");
    let mut machine = block_on(
        scanner_awaitable::Scanner {
            buffer: &text,
            released: Vec::new(),
        }
        .state_machine()
        .init(&mut ()),
    );

    let trace = block_on(drive_awaitable(&mut machine, &mut (), &SCANNER_EVENTS));

    assert_eq!(trace, expected_scanner_trace());
    assert_eq!(machine.released, ["hel"]);
}

/// The awaitable scanner that the macro is expected to generate, written by
/// hand. Each function that takes the context names its two lifetimes, because
/// the compiler rejects the anonymous form in an `async fn` of an impl.
mod scanner_awaitable_by_hand {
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

        async fn release(&mut self, word: &&'a str) {
            self.released.push(word);
            pause().await;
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

    impl<'a> awaitable::Behavior for Scanner<'a> {
        async fn state_event<'ctx, 'data: 'ctx>(
            &mut self,
            state: &mut State<'a>,
            event: &Input,
            _context: &mut Self::Context<'ctx, 'data>,
        ) -> Result<Outcome<Self>, Never> {
            match state {
                State::Idle => Ok(self.idle(event)),
                State::Holding { word } => Ok(Self::holding(event, word)),
                State::Counting { count } => Ok(self.counting(event, count)),
            }
        }

        async fn composite_event<'ctx, 'data: 'ctx>(
            &mut self,
            composite: Never,
            _event: &Input,
            _context: &mut Self::Context<'ctx, 'data>,
        ) -> Result<Outcome<Self>, Never> {
            match composite {}
        }

        async fn state_exit<'ctx, 'data: 'ctx>(
            &mut self,
            state: &mut State<'a>,
            _context: &mut Self::Context<'ctx, 'data>,
        ) -> Result<(), Never> {
            if let State::Holding { word } = state {
                self.release(word).await;
            }

            Ok(())
        }

        async fn effect<'ctx, 'data: 'ctx>(
            &mut self,
            _effect: (),
            _context: &mut Self::Context<'ctx, 'data>,
        ) -> Result<(), Never> {
            Ok(())
        }

        async fn choice<'ctx, 'data: 'ctx>(
            &mut self,
            choice: Never,
            _context: &mut Self::Context<'ctx, 'data>,
        ) -> Result<Target<Self>, Never> {
            match choice {}
        }
    }
}

#[test]
fn hand_written_awaitable_machine_that_borrows_a_buffer_has_the_trace_of_the_generated_machine() {
    let text = String::from("hello world");
    let mut by_hand = block_on(
        awaitable::Uninitialized::new(scanner_awaitable_by_hand::Scanner {
            buffer: &text,
            released: Vec::new(),
        })
        .init(&mut ()),
    );

    let trace = block_on(drive_awaitable(&mut by_hand, &mut (), &SCANNER_EVENTS));

    assert_eq!(trace, expected_scanner_trace());
    assert_eq!(by_hand.released, ["hel"]);
}

// MARK: Awaitable type parameter

/// The awaitable sensor over a type parameter with a bound. Its entry behavior
/// is an `async fn` that calls a method of the device and suspends.
mod sensor_awaitable {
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

        async fn power_up(&mut self) {
            self.driver.power_on();
            pause().await;
        }
    }
}

#[test]
fn awaitable_machine_over_a_type_parameter_calls_a_method_of_the_parameter_in_its_entry_behavior() {
    let mut machine = block_on(
        sensor_awaitable::Sensor {
            driver: Counting::new(),
        }
        .state_machine()
        .init(&mut ()),
    );

    let trace = block_on(drive_awaitable(&mut machine, &mut (), &SENSOR_COMMANDS));

    assert_eq!(trace, expected_sensor_trace());
    assert_eq!(machine.driver.power_ons, 3);
    assert_eq!(machine.driver.next, 12);
}

/// The awaitable sensor that the macro is expected to generate, written by
/// hand.
mod sensor_awaitable_by_hand {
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

        async fn power_up(&mut self) {
            self.driver.power_on();
            pause().await;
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

    impl<D: Driver> awaitable::Behavior for Sensor<D> {
        async fn state_event<'ctx, 'data: 'ctx>(
            &mut self,
            state: &mut State<D>,
            event: &Command,
            _context: &mut Self::Context<'ctx, 'data>,
        ) -> Result<Outcome<Self>, Never> {
            match state {
                State::Off => Ok(Self::off(event)),
                State::Ready => Ok(self.ready(event)),
                State::Reading { sample } => Ok(self.reading(event, sample)),
            }
        }

        async fn composite_event<'ctx, 'data: 'ctx>(
            &mut self,
            composite: Never,
            _event: &Command,
            _context: &mut Self::Context<'ctx, 'data>,
        ) -> Result<Outcome<Self>, Never> {
            match composite {}
        }

        async fn state_entry<'ctx, 'data: 'ctx>(
            &mut self,
            state: &mut State<D>,
            _context: &mut Self::Context<'ctx, 'data>,
        ) -> Result<(), Never> {
            if let State::Ready = state {
                self.power_up().await;
            }

            Ok(())
        }

        async fn effect<'ctx, 'data: 'ctx>(
            &mut self,
            _effect: (),
            _context: &mut Self::Context<'ctx, 'data>,
        ) -> Result<(), Never> {
            Ok(())
        }

        async fn choice<'ctx, 'data: 'ctx>(
            &mut self,
            choice: Never,
            _context: &mut Self::Context<'ctx, 'data>,
        ) -> Result<Target<Self>, Never> {
            match choice {}
        }
    }
}

#[test]
fn hand_written_awaitable_machine_over_a_type_parameter_has_the_trace_of_the_generated_machine() {
    let mut by_hand = block_on(
        awaitable::Uninitialized::new(sensor_awaitable_by_hand::Sensor {
            driver: Counting::new(),
        })
        .init(&mut ()),
    );

    let trace = block_on(drive_awaitable(&mut by_hand, &mut (), &SENSOR_COMMANDS));

    assert_eq!(trace, expected_sensor_trace());
    assert_eq!(by_hand.driver.power_ons, 3);
    assert_eq!(by_hand.driver.next, 12);
}
