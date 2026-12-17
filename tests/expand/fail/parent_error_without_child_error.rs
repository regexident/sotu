use sotu::prelude::*;

struct Open;

mod door {
    use super::*;

    #[derive(Event)]
    pub enum Input {
        Open(Open),
    }

    pub struct Jammed;

    #[derive(Default)]
    pub struct Door;

    #[state_machine(initial = State::Closed, event = event: Input, error = Jammed)]
    impl Door {
        #[state]
        fn closed(event: &Input) -> Result<Outcome<Self>, Jammed> {
            match event {
                Input::Open(_) => Err(Jammed),
            }
        }
    }
}

struct Broken;

#[derive(Event)]
enum Input {
    Open(Open),
}

#[derive(Default)]
struct Washer {
    door: sotu::Submachine<door::Door>,
}

#[state_machine(initial = State::Idle, event = event: Input, error = Broken)]
impl Washer {
    #[state]
    fn idle(event: &Input) -> Outcome<Self> {
        match event {
            Input::Open(_) => Handled,
        }
    }

    #[submachine_state(machine = door::Door, field = door)]
    fn loading(event: &Input) -> Outcome<Self> {
        match event {
            Input::Open(_) => Handled,
        }
    }
}

fn main() {}
