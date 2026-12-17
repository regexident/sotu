// sotu[verify submachine.modes]
use sotu::prelude::*;

struct Open;

mod door {
    use super::*;

    #[derive(Event)]
    pub enum Input {
        Open(Open),
    }

    #[derive(Default)]
    pub struct Door;

    #[state_machine(initial = State::Closed, event = event: Input)]
    impl Door {
        #[state]
        async fn closed(event: &Input) -> Outcome<Self> {
            match event {
                Input::Open(_) => Handled,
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

    #[submachine_state(machine = door::Door, field = door)]
    fn loading(event: &Input) -> Outcome<Self> {
        match event {
            Input::Open(_) => Handled,
        }
    }
}

fn main() {}
