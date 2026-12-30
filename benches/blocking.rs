//! Run-time benchmarks of the blocking engine.
//!
//! Each scenario sends a fixed sequence of events to a generated machine. The
//! behaviors of the machines do nothing, so that the cost of the engine is
//! almost all of the measured time. The sequence of each scenario ends in the
//! state in which it starts. The time that criterion reports is for the whole
//! sequence, and the name of the scenario has the number of events in it.
//!
//! The machines are small, and the compiler can fold the work for a sequence
//! that it knows at compile time. For this reason a function that the compiler
//! does not inline sends the events, and the caller hides the table of events
//! from the compiler. The function returns a number for the response to each
//! event, so that the compiler keeps the work that tells the responses apart.
//!
//! Before a scenario is measured, it runs the sequence once and checks the
//! response to each event and the state at the end. A change of the engine
//! that alters the behavior fails the benchmark and does not only change a
//! time.
//!
//! The macro generates the `State` type of a machine in the module of the
//! machine, so each scenario has a module of its own.

use criterion::{criterion_group, criterion_main};
use sotu::prelude::{Failure, Machine, Response};

/// Maps the response to an event to a number that is different for each kind of
/// response.
fn response_code<M: Machine>(result: Result<Response<M>, Failure<M>>) -> u8 {
    match result {
        Ok(Response::Consumed) => 1,
        Ok(Response::Transitioned) => 2,
        Ok(Response::Discarded) => 3,
        Ok(Response::Deferred(_)) => 4,
        Ok(Response::Terminated) => 5,
        Err(_) => 0,
    }
}

// MARK: Flat

mod flat {
    use std::hint::black_box;

    use criterion::Criterion;
    use sotu::blocking::StateMachine;
    use sotu::prelude::*;

    use super::response_code;

    /// The events of the machine.
    #[derive(Copy, Clone)]
    enum Press {
        Toggle,
        Dim,
        Other,
    }

    /// A machine of two states without hierarchy. `Dim` is consumed without a
    /// transition, and `Other` finds no handler.
    struct Lamp;

    #[state_machine(initial = State::Off)]
    impl Lamp {
        #[state]
        fn off(event: &Press) -> Outcome<Self> {
            match event {
                Press::Toggle => Transition(State::On.into()),
                Press::Dim => Handled,
                Press::Other => Unhandled,
            }
        }

        #[state]
        fn on(event: &Press) -> Outcome<Self> {
            match event {
                Press::Toggle => Transition(State::Off.into()),
                Press::Dim => Handled,
                Press::Other => Unhandled,
            }
        }
    }

    const EVENTS: [Press; 8] = [
        Press::Toggle,
        Press::Dim,
        Press::Other,
        Press::Toggle,
        Press::Toggle,
        Press::Other,
        Press::Dim,
        Press::Toggle,
    ];

    /// The response codes that the engine returns for `EVENTS` in the state
    /// `State::Off`.
    const RESPONSES: [u8; 8] = [2, 1, 3, 2, 2, 3, 1, 2];

    /// Sends `events` to `machine` and returns the response code of each event.
    #[inline(never)]
    fn run(machine: &mut StateMachine<Lamp>, events: &[Press; 8]) -> [u8; 8] {
        let mut codes = [0; 8];

        for (code, event) in codes.iter_mut().zip(events) {
            *code = response_code(machine.handle(*event, &mut ()));
        }

        codes
    }

    pub(super) fn benchmark(criterion: &mut Criterion) {
        let mut machine = Lamp.state_machine().init(&mut ());

        assert_eq!(run(&mut machine, &EVENTS), RESPONSES);
        assert!(matches!(machine.state(), Some(State::Off)));

        criterion.bench_function("flat/8_events", |bencher| {
            bencher.iter(|| black_box(run(black_box(&mut machine), black_box(&EVENTS))));
        });
    }
}

// MARK: Hierarchy

mod hierarchy {
    use std::hint::black_box;

    use criterion::Criterion;
    use sotu::blocking::StateMachine;
    use sotu::prelude::*;

    use super::response_code;

    /// The events of the machine.
    #[derive(Copy, Clone)]
    enum Step {
        /// Answered by `Idle`: a transition to `Deepest`, which crosses the
        /// boundaries of `Top`, `Middle` and `Lower`.
        Descend,
        /// Answered by `Deepest` and `Beside`: a transition to the sibling.
        Sideways,
        /// Answered by `Top`: consumed without a transition. Both leaves leave
        /// the event unhandled, so the selection walks up three levels.
        Ping,
        /// Answered by `Top`: a transition to `Idle`, which crosses the same
        /// boundaries in the other direction.
        Ascend,
    }

    /// A machine with four levels:
    ///
    /// ```plain
    /// Idle
    /// Top
    ///   Middle
    ///     Lower
    ///       Deepest
    ///       Beside
    /// ```
    struct Tower;

    #[state_machine(initial = State::Idle)]
    impl Tower {
        #[state]
        fn idle(event: &Step) -> Outcome<Self> {
            match event {
                Step::Descend => Transition(Target::from(State::Deepest)),
                _ => Unhandled,
            }
        }

        #[composite_state(initial = Target::from(CompositeState::Middle))]
        fn top(event: &Step) -> Outcome<Self> {
            match event {
                Step::Ping => Handled,
                Step::Ascend => Transition(Target::from(State::Idle)),
                _ => Unhandled,
            }
        }

        #[composite_state(parent = top, initial = Target::from(CompositeState::Lower))]
        fn middle() -> Outcome<Self> {
            Unhandled
        }

        #[composite_state(parent = middle, initial = Target::from(State::Deepest))]
        fn lower() -> Outcome<Self> {
            Unhandled
        }

        #[state(parent = lower)]
        fn deepest(event: &Step) -> Outcome<Self> {
            match event {
                Step::Sideways => Transition(Target::from(State::Beside)),
                _ => Unhandled,
            }
        }

        #[state(parent = lower)]
        fn beside(event: &Step) -> Outcome<Self> {
            match event {
                Step::Sideways => Transition(Target::from(State::Deepest)),
                _ => Unhandled,
            }
        }
    }

    const EVENTS: [Step; 6] = [
        Step::Descend,
        Step::Sideways,
        Step::Ping,
        Step::Sideways,
        Step::Ascend,
        Step::Ping,
    ];

    /// The response codes that the engine returns for `EVENTS` in the state
    /// `State::Idle`.
    const RESPONSES: [u8; 6] = [2, 2, 1, 2, 2, 3];

    /// Sends `events` to `machine` and returns the response code of each event.
    #[inline(never)]
    fn run(machine: &mut StateMachine<Tower>, events: &[Step; 6]) -> [u8; 6] {
        let mut codes = [0; 6];

        for (code, event) in codes.iter_mut().zip(events) {
            *code = response_code(machine.handle(*event, &mut ()));
        }

        codes
    }

    pub(super) fn benchmark(criterion: &mut Criterion) {
        let mut machine = Tower.state_machine().init(&mut ());

        assert_eq!(run(&mut machine, &EVENTS), RESPONSES);
        assert!(matches!(machine.state(), Some(State::Idle)));

        criterion.bench_function("hierarchy/6_events", |bencher| {
            bencher.iter(|| black_box(run(black_box(&mut machine), black_box(&EVENTS))));
        });
    }
}

// MARK: Completion

mod completion {
    use std::hint::black_box;

    use criterion::Criterion;
    use sotu::blocking::StateMachine;
    use sotu::prelude::*;

    use super::response_code;

    /// The events of the machine.
    #[derive(Copy, Clone)]
    enum Signal {
        /// Answered by `Idle`: a transition to `First`, which starts a chain
        /// of four completion transitions that ends in `Rest`.
        Start,
        /// Answered by `Rest`: a transition to `Idle`.
        Reset,
    }

    /// A machine in which each of the states `First`, `Second`, `Third` and
    /// `Fourth` completes into the next state as soon as it is entered.
    struct Chain;

    #[state_machine(initial = State::Idle)]
    impl Chain {
        #[state]
        fn idle(event: &Signal) -> Outcome<Self> {
            match event {
                Signal::Start => Transition(Target::from(State::First)),
                Signal::Reset => Unhandled,
            }
        }

        #[state(completion = first_done)]
        fn first() -> Outcome<Self> {
            Unhandled
        }

        #[state(completion = second_done)]
        fn second() -> Outcome<Self> {
            Unhandled
        }

        #[state(completion = third_done)]
        fn third() -> Outcome<Self> {
            Unhandled
        }

        #[state(completion = fourth_done)]
        fn fourth() -> Outcome<Self> {
            Unhandled
        }

        #[state]
        fn rest(event: &Signal) -> Outcome<Self> {
            match event {
                Signal::Reset => Transition(Target::from(State::Idle)),
                Signal::Start => Unhandled,
            }
        }

        fn first_done() -> Outcome<Self> {
            Transition(Target::from(State::Second))
        }

        fn second_done() -> Outcome<Self> {
            Transition(Target::from(State::Third))
        }

        fn third_done() -> Outcome<Self> {
            Transition(Target::from(State::Fourth))
        }

        fn fourth_done() -> Outcome<Self> {
            Transition(Target::from(State::Rest))
        }
    }

    const EVENTS: [Signal; 4] = [Signal::Start, Signal::Reset, Signal::Start, Signal::Reset];

    /// The response codes that the engine returns for `EVENTS` in the state
    /// `State::Idle`.
    const RESPONSES: [u8; 4] = [2, 2, 2, 2];

    /// Sends `events` to `machine` and returns the response code of each event.
    #[inline(never)]
    fn run(machine: &mut StateMachine<Chain>, events: &[Signal; 4]) -> [u8; 4] {
        let mut codes = [0; 4];

        for (code, event) in codes.iter_mut().zip(events) {
            *code = response_code(machine.handle(*event, &mut ()));
        }

        codes
    }

    pub(super) fn benchmark(criterion: &mut Criterion) {
        let mut machine = Chain.state_machine().init(&mut ());

        assert_eq!(run(&mut machine, &EVENTS), RESPONSES);
        assert!(matches!(machine.state(), Some(State::Idle)));

        criterion.bench_function("completion/4_events", |bencher| {
            bencher.iter(|| black_box(run(black_box(&mut machine), black_box(&EVENTS))));
        });
    }
}

// MARK: Choice

mod choice {
    use std::hint::black_box;

    use criterion::Criterion;
    use sotu::prelude::*;

    /// The events of the machine.
    #[derive(Copy, Clone)]
    enum Signal {
        /// Answered by `Idle`: a transition with the effect `Flip` to the
        /// choice `Pick`, whose function reads the data that the effect changed.
        Choose,
        /// Answered by `Left` and `Right`: a transition to `Idle`.
        Return,
    }

    /// The effect of a transition to the choice. It changes the data of the
    /// machine that the choice function reads.
    struct Flip;

    /// A machine in which the choice `Pick` in the composite state `Panel` goes
    /// to `Left` and to `Right` in turn.
    ///
    /// ```plain
    /// Idle
    /// Panel
    ///   Left
    ///   Right
    ///   choice Pick
    /// ```
    struct Selector {
        left: bool,
    }

    #[state_machine(initial = State::Idle, effect = Flip)]
    impl Selector {
        #[state]
        fn idle(event: &Signal) -> Outcome<Self> {
            match event {
                Signal::Choose => Transition(Choice::Pick.into()).with(Flip),
                Signal::Return => Unhandled,
            }
        }

        #[composite_state(initial = State::Left)]
        fn panel() -> Outcome<Self> {
            Unhandled
        }

        #[state(parent = panel)]
        fn left(event: &Signal) -> Outcome<Self> {
            match event {
                Signal::Return => Transition(Target::from(State::Idle)),
                Signal::Choose => Unhandled,
            }
        }

        #[state(parent = panel)]
        fn right(event: &Signal) -> Outcome<Self> {
            match event {
                Signal::Return => Transition(Target::from(State::Idle)),
                Signal::Choose => Unhandled,
            }
        }

        #[choice(parent = panel)]
        fn pick(&self) -> Target<Self> {
            match self.left {
                true => Target::from(State::Left),
                false => Target::from(State::Right),
            }
        }

        #[effect]
        fn apply(&mut self, _effect: Flip) {
            self.left = !self.left;
        }
    }

    const EVENTS: [Signal; 4] = [
        Signal::Choose,
        Signal::Return,
        Signal::Choose,
        Signal::Return,
    ];

    pub(super) fn benchmark(criterion: &mut Criterion) {
        let mut machine = Selector { left: false }.state_machine().init(&mut ());

        criterion.bench_function("choice/4_events", |bencher| {
            bencher.iter(|| {
                let machine = black_box(&mut machine);

                for event in EVENTS {
                    let _ = black_box(machine.handle(black_box(event), &mut ()));
                }
            });
        });
    }
}

// MARK: History

mod history {
    use std::hint::black_box;

    use criterion::Criterion;
    use sotu::blocking::StateMachine;
    use sotu::prelude::*;

    use super::response_code;

    /// The events of the machine.
    #[derive(Copy, Clone)]
    enum Signal {
        /// Answered by `Idle`: a transition to the history of `Deck`.
        Open,
        /// Answered by `Ready` and `Verse`: a transition to the other leaf.
        Swap,
        /// Answered by `Deck`: a transition to `Idle`, which records the leaf in
        /// the history of `Deck`.
        Close,
    }

    /// A machine in which `Deck` records deep history. The leaf that a `Close`
    /// leaves is the leaf that the next `Open` enters, so each `Open` after the
    /// first restores a leaf and runs no initial transition.
    ///
    /// ```plain
    /// Idle
    /// Deck (deep history)
    ///   Ready
    ///   Track
    ///     Verse
    /// ```
    struct Player;

    #[state_machine(initial = State::Idle)]
    impl Player {
        #[state]
        fn idle(event: &Signal) -> Outcome<Self> {
            match event {
                Signal::Open => Transition(Target::history(CompositeState::Deck)),
                _ => Unhandled,
            }
        }

        #[composite_state(initial = State::Ready, history = deep)]
        fn deck(event: &Signal) -> Outcome<Self> {
            match event {
                Signal::Close => Transition(Target::from(State::Idle)),
                _ => Unhandled,
            }
        }

        #[state(parent = deck)]
        fn ready(event: &Signal) -> Outcome<Self> {
            match event {
                Signal::Swap => Transition(Target::from(State::Verse)),
                _ => Unhandled,
            }
        }

        #[composite_state(parent = deck, initial = State::Verse)]
        fn track() -> Outcome<Self> {
            Unhandled
        }

        #[state(parent = track)]
        fn verse(event: &Signal) -> Outcome<Self> {
            match event {
                Signal::Swap => Transition(Target::from(State::Ready)),
                _ => Unhandled,
            }
        }
    }

    const EVENTS: [Signal; 6] = [
        Signal::Open,
        Signal::Swap,
        Signal::Close,
        Signal::Open,
        Signal::Swap,
        Signal::Close,
    ];

    /// The response codes that the engine returns for `EVENTS` in the state
    /// `State::Idle`.
    const RESPONSES: [u8; 6] = [2, 2, 2, 2, 2, 2];

    /// Sends `events` to `machine` and returns the response code of each event.
    #[inline(never)]
    fn run(machine: &mut StateMachine<Player>, events: &[Signal; 6]) -> [u8; 6] {
        let mut codes = [0; 6];

        for (code, event) in codes.iter_mut().zip(events) {
            *code = response_code(machine.handle(*event, &mut ()));
        }

        codes
    }

    pub(super) fn benchmark(criterion: &mut Criterion) {
        let mut machine = Player.state_machine().init(&mut ());

        assert_eq!(run(&mut machine, &EVENTS), RESPONSES);
        assert!(matches!(machine.state(), Some(State::Idle)));

        criterion.bench_function("history/6_events", |bencher| {
            bencher.iter(|| black_box(run(black_box(&mut machine), black_box(&EVENTS))));
        });
    }
}

// MARK: Submachine

mod submachine {
    use std::hint::black_box;

    use criterion::Criterion;
    use sotu::blocking::StateMachine;
    use sotu::prelude::*;

    use self::valve::{Turn, Valve};
    use super::response_code;

    /// The child machine, in a module of its own because the macro generates
    /// its `State` type in the module of the machine.
    pub(super) mod valve {
        use sotu::prelude::*;

        /// Opens a shut valve and shuts an open valve.
        #[derive(Copy, Clone)]
        pub(crate) struct Turn;

        /// The events of the valve.
        #[derive(Copy, Clone, Event)]
        pub(crate) enum Knob {
            Turn(Turn),
        }

        /// A child machine of two states.
        #[derive(Default)]
        pub(crate) struct Valve;

        #[state_machine(initial = State::Shut, visibility = pub(crate))]
        impl Valve {
            #[state]
            fn shut(event: &Knob) -> Outcome<Self> {
                match event {
                    Knob::Turn(_) => Transition(State::Open.into()),
                }
            }

            #[state]
            fn open(event: &Knob) -> Outcome<Self> {
                match event {
                    Knob::Turn(_) => Transition(State::Shut.into()),
                }
            }
        }
    }

    /// The commands that the parent answers.
    #[derive(Copy, Clone)]
    enum Command {
        /// Answered by `Idle`: a transition to `Running`, which starts the child.
        Start,
        /// Answered by the handler of `Running`, because the child has no use
        /// for it.
        Ping,
        /// Answered by the handler of `Running`: a transition to `Idle`, which
        /// ends the child.
        Stop,
        /// Answered by no state.
        Other,
    }

    /// The events of the parent: its commands, and the event of the child.
    #[derive(Copy, Clone, Event)]
    enum Signal {
        Command(Command),
        Turn(Turn),
    }

    /// A machine with one submachine state that runs a `Valve`. The event
    /// `Turn` goes to the child first, and the event `Ping` reaches the handler
    /// of the submachine state after the child did not handle it.
    ///
    /// ```plain
    /// Idle
    /// Running: submachine state of Valve
    /// ```
    struct Plant {
        valve: sotu::Submachine<Valve>,
    }

    #[state_machine(initial = State::Idle, visibility = pub(self))]
    impl Plant {
        #[state]
        fn idle(event: &Signal) -> Outcome<Self> {
            match event {
                Signal::Command(Command::Start) => Transition(State::running()),
                _ => Unhandled,
            }
        }

        #[submachine_state(machine = Valve, field = valve)]
        fn running(event: &Signal) -> Outcome<Self> {
            match event {
                Signal::Command(Command::Ping) => Handled,
                Signal::Command(Command::Stop) => Transition(State::Idle.into()),
                _ => Unhandled,
            }
        }
    }

    const EVENTS: [Signal; 8] = [
        Signal::Command(Command::Start),
        Signal::Turn(Turn),
        Signal::Command(Command::Ping),
        Signal::Turn(Turn),
        Signal::Command(Command::Other),
        Signal::Command(Command::Stop),
        Signal::Command(Command::Other),
        Signal::Command(Command::Ping),
    ];

    /// The response codes that the engine returns for `EVENTS` in the state
    /// `State::Idle`.
    const RESPONSES: [u8; 8] = [2, 2, 1, 2, 3, 2, 3, 3];

    /// Sends `events` to `machine` and returns the response code of each event.
    #[inline(never)]
    fn run(machine: &mut StateMachine<Plant>, events: &[Signal; 8]) -> [u8; 8] {
        let mut codes = [0; 8];

        for (code, event) in codes.iter_mut().zip(events) {
            *code = response_code(machine.handle(*event, &mut ()));
        }

        codes
    }

    pub(super) fn benchmark(criterion: &mut Criterion) {
        let mut machine = Plant {
            valve: sotu::Submachine::new(Valve),
        }
        .state_machine()
        .init(&mut ());

        assert_eq!(run(&mut machine, &EVENTS), RESPONSES);
        assert!(matches!(machine.state(), Some(State::Idle)));

        criterion.bench_function("submachine/8_events", |bencher| {
            bencher.iter(|| black_box(run(black_box(&mut machine), black_box(&EVENTS))));
        });
    }
}

// MARK: Nested Submachine

mod submachine_nested {
    use std::hint::black_box;

    use criterion::Criterion;
    use sotu::blocking::StateMachine;
    use sotu::prelude::*;

    use self::pump::{Pump, Switch};
    use super::response_code;
    use super::submachine::valve::{Turn, Valve};

    /// The middle machine, which is a child and has a child.
    mod pump {
        use sotu::prelude::*;

        use crate::submachine::valve::{Turn, Valve};

        /// The commands of the pump.
        #[derive(Copy, Clone)]
        pub(super) enum Switch {
            /// Answered by `Standby`: a transition to `Pumping`, which starts
            /// the valve.
            Engage,
            /// Answered by the handler of `Pumping`: a transition to
            /// `Standby`, which ends the valve.
            Release,
        }

        /// The events of the pump: its commands, and the event of the valve.
        #[derive(Copy, Clone, Event)]
        pub(super) enum Lever {
            Switch(Switch),
            Turn(Turn),
        }

        /// A machine with one submachine state that runs a `Valve`.
        ///
        /// ```plain
        /// Standby
        /// Pumping: submachine state of Valve
        /// ```
        pub(super) struct Pump {
            pub(super) valve: sotu::Submachine<Valve>,
        }

        #[state_machine(initial = State::Standby, visibility = pub(super))]
        impl Pump {
            #[state]
            fn standby(event: &Lever) -> Outcome<Self> {
                match event {
                    Lever::Switch(Switch::Engage) => Transition(State::pumping()),
                    _ => Unhandled,
                }
            }

            #[submachine_state(machine = Valve, field = valve)]
            fn pumping(event: &Lever) -> Outcome<Self> {
                match event {
                    Lever::Switch(Switch::Release) => Transition(State::Standby.into()),
                    _ => Unhandled,
                }
            }
        }
    }

    /// The commands that the parent answers.
    #[derive(Copy, Clone)]
    enum Command {
        /// Answered by `Idle`: a transition to `Running`, which starts the pump.
        Start,
        /// Answered by the handler of `Running`, because no child has a use for
        /// it.
        Ping,
        /// Answered by the handler of `Running`: a transition to `Idle`, which
        /// ends the pump.
        Stop,
    }

    /// The events of the parent: its commands, and the events of the pump.
    #[derive(Copy, Clone, Event)]
    enum Signal {
        Command(Command),
        Switch(Switch),
        Turn(Turn),
    }

    /// A machine with one submachine state that runs a `Pump`, which has a
    /// submachine state that runs a `Valve`. The event `Switch` goes to the
    /// pump, and the event `Turn` crosses both boundaries to the valve.
    ///
    /// ```plain
    /// Idle
    /// Running: submachine state of Pump
    ///   Standby
    ///   Pumping: submachine state of Valve
    /// ```
    struct Station {
        pump: sotu::Submachine<Pump>,
    }

    #[state_machine(initial = State::Idle, visibility = pub(self))]
    impl Station {
        #[state]
        fn idle(event: &Signal) -> Outcome<Self> {
            match event {
                Signal::Command(Command::Start) => Transition(State::running()),
                _ => Unhandled,
            }
        }

        #[submachine_state(machine = Pump, field = pump)]
        fn running(event: &Signal) -> Outcome<Self> {
            match event {
                Signal::Command(Command::Ping) => Handled,
                Signal::Command(Command::Stop) => Transition(State::Idle.into()),
                _ => Unhandled,
            }
        }
    }

    const EVENTS: [Signal; 8] = [
        Signal::Command(Command::Start),
        Signal::Switch(Switch::Engage),
        Signal::Turn(Turn),
        Signal::Command(Command::Ping),
        Signal::Turn(Turn),
        Signal::Switch(Switch::Release),
        Signal::Turn(Turn),
        Signal::Command(Command::Stop),
    ];

    /// The response codes that the engine returns for `EVENTS` in the state
    /// `State::Idle`. `Switch::Release` ends the valve, so no state handles the
    /// `Turn` that follows it.
    const RESPONSES: [u8; 8] = [2, 2, 2, 1, 2, 2, 3, 2];

    /// Sends `events` to `machine` and returns the response code of each event.
    #[inline(never)]
    fn run(machine: &mut StateMachine<Station>, events: &[Signal; 8]) -> [u8; 8] {
        let mut codes = [0; 8];

        for (code, event) in codes.iter_mut().zip(events) {
            *code = response_code(machine.handle(*event, &mut ()));
        }

        codes
    }

    pub(super) fn benchmark(criterion: &mut Criterion) {
        let mut machine = Station {
            pump: sotu::Submachine::new(Pump {
                valve: sotu::Submachine::new(Valve),
            }),
        }
        .state_machine()
        .init(&mut ());

        assert_eq!(run(&mut machine, &EVENTS), RESPONSES);
        assert!(matches!(machine.state(), Some(State::Idle)));

        criterion.bench_function("submachine_nested/8_events", |bencher| {
            bencher.iter(|| black_box(run(black_box(&mut machine), black_box(&EVENTS))));
        });
    }
}

criterion_group!(
    scenarios,
    flat::benchmark,
    hierarchy::benchmark,
    completion::benchmark,
    choice::benchmark,
    history::benchmark,
    submachine::benchmark,
    submachine_nested::benchmark
);
criterion_main!(scenarios);
