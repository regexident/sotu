use sotu::prelude::*;

struct Lamp;

enum Input {
    Press,
}

#[state_machine(initial = State::Off)]
impl Lamp {
    #[state(completion = settle)]
    fn off(event: &Input) -> Outcome<Self> {
        match event {
            Input::Press => Handled,
        }
    }

    fn settle(event: &Input) -> Outcome<Self> {
        Handled
    }
}

fn main() {}
