use sotu::prelude::*;

struct Open;

enum Exit {
    Closed,
}

mod door {
    use super::*;

    #[derive(Event)]
    pub enum Input {
        Open(Open),
    }

    #[derive(Default)]
    pub struct Door;

    #[state_machine(initial = State::Closed, event = event: Input, exit_point = Exit)]
    impl Door {
        #[state]
        fn closed(event: &Input) -> Outcome<Self> {
            match event {
                Input::Open(_) => Transition(Target::exit(Exit::Closed)),
            }
        }
    }
}

#[derive(Event)]
enum Input {
    Open(Open),
}

#[derive(Default)]
struct Washer {
    door: sotu::Submachine<door::Door>,
}

#[state_machine(initial = State::Idle, event = event: Input)]
impl Washer {
    #[state]
    fn idle(event: &Input) -> Outcome<Self> {
        match event {
            Input::Open(_) => Handled,
        }
    }

    #[submachine_state(machine = door::Door, field = door, exit_point = leave)]
    fn loading(event: &Input) -> Outcome<Self> {
        match event {
            Input::Open(_) => Handled,
        }
    }

    fn leave(_exit_point: Exit) -> Outcome<Self> {
        Transition(Target::from(State::Idle))
    }
}

fn main() {}
