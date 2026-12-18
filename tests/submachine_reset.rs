//! Tests that a reset of a root machine clears the history of the machines in
//! its submachine states at each depth.
//!
//! The machines are generated. An outer machine runs a middle machine in its
//! submachine state `Bay`, and the middle machine runs a lamp in its submachine
//! state `Light`. The middle machine and the lamp record history. Each entry
//! behavior writes its name to the context, so each test compares the complete
//! trace of a step.
//!
//! ```plain
//! Outer              Middle                         Lamp
//!   Idle               initial: history of Wing       initial: history of Zone
//!   Bay: Middle        Wing (shallow history)         Zone (shallow history)
//!                        Hall (initial)                 Low (initial)
//!                        Light: Lamp                    High
//!                                                     Off
//! ```

#![cfg(feature = "macros")]
#![deny(warnings, missing_docs, clippy::all)]

use sotu::blocking::{StateMachine, Uninitialized};

/// The trace of a step. It is also the context of the machines.
type Trace = Vec<&'static str>;

/// Moves a lamp from `Low` to `High`.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
struct Raise;

/// Moves a lamp out of `Zone` to `Off`.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
struct Switch;

/// Moves a middle machine from `Hall` to `Light`.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
struct Go;

/// Moves an outer machine from `Idle` to `Bay`.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
struct Enter;

/// Moves an outer machine from `Bay` to `Idle`.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
struct Leave;

mod lamp {
    //! The innermost machine, with a composite state that records history.

    use sotu::prelude::*;

    use super::{Raise, Switch, Trace};

    /// The events of a lamp.
    #[derive(Eq, PartialEq, Debug, Event)]
    pub(crate) enum Input {
        Raise(Raise),
        Switch(Switch),
    }

    /// A lamp.
    #[derive(Default, Debug)]
    pub(crate) struct Lamp;

    #[state_machine(
        initial = Target::history(CompositeState::Zone),
        event = event: Input,
        context = trace: Trace,
        visibility = pub(crate),
        derive(Copy, Clone, Eq, PartialEq, Debug),
    )]
    impl Lamp {
        #[composite_state(initial = State::Low, history = shallow)]
        fn zone(event: &Input) -> Outcome<Self> {
            match event {
                Input::Switch(_) => Transition(State::Off.into()),
                Input::Raise(_) => Unhandled,
            }
        }

        #[state(parent = zone, entry = low_entry)]
        fn low(event: &Input) -> Outcome<Self> {
            match event {
                Input::Raise(_) => Transition(State::High.into()),
                Input::Switch(_) => Unhandled,
            }
        }

        #[state(parent = zone, entry = high_entry)]
        fn high() -> Outcome<Self> {
            Unhandled
        }

        #[state]
        fn off() -> Outcome<Self> {
            Unhandled
        }

        fn low_entry(trace: &mut Trace) {
            trace.push("low.entry");
        }

        fn high_entry(trace: &mut Trace) {
            trace.push("high.entry");
        }
    }
}

mod middle {
    //! The machine in the middle: a child that has a child.

    use sotu::Submachine;
    use sotu::prelude::*;

    use super::lamp::Lamp;
    use super::{Go, Raise, Switch, Trace};

    /// The events of a middle machine. It carries the events of its lamp.
    #[derive(Eq, PartialEq, Debug, Event)]
    pub(crate) enum Input {
        Raise(Raise),
        Switch(Switch),
        Go(Go),
    }

    /// A middle machine. It owns the lamp of its submachine state.
    #[derive(Default, Debug)]
    pub(crate) struct Middle {
        light: Submachine<Lamp>,
    }

    #[state_machine(
        initial = Target::history(CompositeState::Wing),
        event = event: Input,
        context = trace: Trace,
        visibility = pub(crate),
        derive(Clone, Eq, PartialEq, Debug),
    )]
    impl Middle {
        #[composite_state(initial = State::Hall, history = shallow)]
        fn wing() -> Outcome<Self> {
            Unhandled
        }

        #[state(parent = wing, entry = hall_entry)]
        fn hall(event: &Input) -> Outcome<Self> {
            match event {
                Input::Go(_) => Transition(State::light()),
                Input::Raise(_) | Input::Switch(_) => Unhandled,
            }
        }

        #[submachine_state(parent = wing, machine = Lamp, field = light, entry = light_entry)]
        fn light() -> Outcome<Self> {
            Unhandled
        }

        fn hall_entry(trace: &mut Trace) {
            trace.push("hall.entry");
        }

        fn light_entry(trace: &mut Trace) {
            trace.push("light.entry");
        }
    }
}

mod outer {
    //! The root machine.

    use sotu::Submachine;
    use sotu::prelude::*;

    use super::middle::Middle;
    use super::{Enter, Go, Leave, Raise, Switch, Trace};

    /// The events of an outer machine. It carries the events of its middle
    /// machine and of the lamp of that machine.
    #[derive(Eq, PartialEq, Debug, Event)]
    pub(crate) enum Input {
        Raise(Raise),
        Switch(Switch),
        Go(Go),
        Enter(Enter),
        Leave(Leave),
    }

    /// An outer machine. It owns the middle machine of its submachine state.
    #[derive(Default, Debug)]
    pub(crate) struct Outer {
        bay: Submachine<Middle>,
    }

    #[state_machine(
        initial = State::Idle,
        event = event: Input,
        context = trace: Trace,
        visibility = pub(crate),
        derive(Clone, Eq, PartialEq, Debug),
    )]
    impl Outer {
        #[state]
        fn idle(event: &Input) -> Outcome<Self> {
            match event {
                Input::Enter(_) => Transition(State::bay()),
                Input::Raise(_) | Input::Switch(_) | Input::Go(_) | Input::Leave(_) => Unhandled,
            }
        }

        #[submachine_state(machine = Middle, field = bay)]
        fn bay(event: &Input) -> Outcome<Self> {
            match event {
                Input::Leave(_) => Transition(State::Idle.into()),
                Input::Raise(_) | Input::Switch(_) | Input::Go(_) | Input::Enter(_) => Unhandled,
            }
        }
    }
}

use outer::{Input, Outer};

/// Sends `event` to `machine` and returns the trace of the step.
fn run(machine: &mut StateMachine<Outer>, event: Input) -> Trace {
    let mut trace = Vec::new();
    let result = machine.handle(event, &mut trace);

    assert!(result.is_ok(), "the step failed: {result:?}");

    trace
}

/// Returns an outer machine in `Idle`.
fn started() -> StateMachine<Outer> {
    Uninitialized::new(Outer::default()).init(&mut Vec::new())
}

// sotu[verify lifecycle.reset]
#[test]
fn a_reset_clears_the_history_of_the_middle_machine_and_of_the_lamp_of_an_inactive_bay() {
    let mut machine = started();

    assert_eq!(run(&mut machine, Input::Enter(Enter)), ["hall.entry"]);
    assert_eq!(
        run(&mut machine, Input::Go(Go)),
        ["light.entry", "low.entry"]
    );
    assert_eq!(run(&mut machine, Input::Raise(Raise)), ["high.entry"]);
    // The exit of `Bay` records `Light` in `Wing` and `High` in `Zone`.
    assert_eq!(run(&mut machine, Input::Leave(Leave)), Vec::<&str>::new());

    let mut reset_trace = Vec::new();
    machine.reset(&mut reset_trace);

    assert_eq!(reset_trace, Vec::<&str>::new());
    // Without the reset, the middle machine would restore `Light`, and the lamp
    // would restore `High`.
    assert_eq!(run(&mut machine, Input::Enter(Enter)), ["hall.entry"]);
    assert_eq!(
        run(&mut machine, Input::Go(Go)),
        ["light.entry", "low.entry"]
    );
}

// sotu[verify lifecycle.reset]
#[test]
fn a_reset_clears_the_history_of_the_lamp_of_an_active_bay() {
    let mut machine = started();

    run(&mut machine, Input::Enter(Enter));
    run(&mut machine, Input::Go(Go));
    run(&mut machine, Input::Raise(Raise));
    // The lamp leaves `Zone` and stays active in `Off`. `Zone` records `High`.
    assert_eq!(run(&mut machine, Input::Switch(Switch)), Vec::<&str>::new());

    let mut reset_trace = Vec::new();
    machine.reset(&mut reset_trace);

    assert_eq!(reset_trace, Vec::<&str>::new());
    assert_eq!(run(&mut machine, Input::Enter(Enter)), ["hall.entry"]);
    // Without the reset, the lamp would restore `High`.
    assert_eq!(
        run(&mut machine, Input::Go(Go)),
        ["light.entry", "low.entry"]
    );
}
