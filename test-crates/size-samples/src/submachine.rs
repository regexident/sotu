//! A machine with one submachine state.

use sotu::blocking::StateMachine;
use sotu::prelude::*;

use self::valve::{Turn, Valve};

/// The child machine, in a module of its own because the macro generates its
/// `State` type in the module of the machine.
pub mod valve {
    use sotu::prelude::*;

    /// Opens a shut valve and shuts an open valve.
    #[derive(Copy, Clone)]
    pub struct Turn;

    /// The events of the valve.
    #[derive(Copy, Clone, Event)]
    pub enum Knob {
        Turn(Turn),
    }

    /// A child machine of two states.
    #[derive(Default)]
    pub struct Valve;

    #[state_machine(initial = State::Shut)]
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
pub enum Command {
    /// Answered by `Idle`: a transition to `Running`, which starts the child.
    Start,
    /// Answered by the handler of `Running`, because the child has no use for
    /// it.
    Ping,
    /// Answered by the handler of `Running`: a transition to `Idle`, which ends
    /// the child.
    Stop,
}

/// The events of the parent: its commands, and the event of the child.
#[derive(Copy, Clone, Event)]
pub enum Signal {
    Command(Command),
    Turn(Turn),
}

/// A machine with these states:
///
/// ```plain
/// Idle
/// Running: submachine state of Valve
/// ```
pub struct Plant {
    valve: sotu::Submachine<Valve>,
}

#[state_machine(initial = State::Idle)]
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

export_size!(LAYOUT_SUBMACHINE_WRAPPER, StateMachine<Plant>);
export_size!(LAYOUT_SUBMACHINE_STATE, State);

/// Creates the machine if `slot` is empty, and then handles `event`.
#[unsafe(no_mangle)]
pub fn size_sample_submachine(slot: &mut Option<StateMachine<Plant>>, event: Signal) -> u8 {
    let machine = slot.get_or_insert_with(|| {
        Plant {
            valve: sotu::Submachine::new(Valve),
        }
        .state_machine()
        .init(&mut ())
    });

    crate::response_code(machine.handle(event, &mut ()))
}
