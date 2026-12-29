use sotu::prelude::*;
use sotu::{EventMap, Submachine};

mod motor {
    use sotu::prelude::*;

    pub struct Motor;

    pub enum Signal {
        Spin,
        Halt,
    }

    pub enum Entry {
        Warm,
    }

    pub enum Exit {
        Done,
    }

    #[state_machine(
        initial = State::Still,
        event = Signal,
        context = u32,
        entry_point = Entry,
        exit_point = Exit,
    )]
    impl Motor {
        #[entry_point]
        fn enter_at(entry_point: Entry) -> Target<Self> {
            match entry_point {
                Entry::Warm => State::Turning.into(),
            }
        }

        #[state]
        fn still(event: &Signal) -> Outcome<Self> {
            match event {
                Signal::Spin => Transition(State::Turning.into()),
                Signal::Halt => Unhandled,
            }
        }

        #[state]
        fn turning(event: &Signal, context: &mut u32) -> Outcome<Self> {
            match event {
                Signal::Spin => {
                    *context += 1;

                    Handled
                }
                Signal::Halt => Transition(Target::exit(Exit::Done)),
            }
        }
    }
}

struct Washer {
    motor: Submachine<motor::Motor>,
}

enum Input {
    Start,
    Agitate,
    Stop,
}

struct Parts<'data> {
    turns: &'data mut u32,
    cycles: u32,
}

struct MotorMap;

impl EventMap<Input, motor::Signal> for MotorMap {
    fn project(event: Input) -> Result<motor::Signal, Input> {
        match event {
            Input::Agitate => Ok(motor::Signal::Spin),
            Input::Stop => Ok(motor::Signal::Halt),
            Input::Start => Err(event),
        }
    }

    fn embed(event: motor::Signal) -> Input {
        match event {
            motor::Signal::Spin => Input::Agitate,
            motor::Signal::Halt => Input::Stop,
        }
    }
}

#[state_machine(initial = State::Idle, event = Input, context = Parts<'data>)]
impl Washer {
    #[state]
    fn idle(event: &Input) -> Outcome<Self> {
        match event {
            Input::Start => Transition(State::washing_via(motor::Entry::Warm)),
            _ => Unhandled,
        }
    }

    #[submachine_state(
        machine = motor::Motor,
        field = motor,
        entry = lock,
        exit = unlock,
        events = MotorMap,
        context = motor_context,
        exit_point = after_motor,
    )]
    fn washing() -> Outcome<Self> {
        Unhandled
    }

    fn lock(context: &mut Parts<'_>) {
        context.cycles += 1;
    }

    fn unlock() {}

    fn motor_context<'a, 'ctx, 'data: 'ctx>(context: &'a mut Parts<'data>) -> &'a mut u32 {
        context.turns
    }

    fn after_motor(exit_point: motor::Exit) -> Target<Self> {
        match exit_point {
            motor::Exit::Done => State::Idle.into(),
        }
    }
}

fn main() {}
