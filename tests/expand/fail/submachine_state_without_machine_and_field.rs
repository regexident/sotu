use sotu::prelude::*;

struct Washer;

enum Input {
    Press,
}

#[state_machine(initial = State::Idle)]
impl Washer {
    #[state]
    fn idle(event: &Input) -> Outcome<Self> {
        match event {
            Input::Press => Handled,
        }
    }

    #[submachine_state]
    fn loading(event: &Input) -> Outcome<Self> {
        match event {
            Input::Press => Handled,
        }
    }
}

fn main() {}
