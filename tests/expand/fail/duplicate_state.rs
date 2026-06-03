use sotu::prelude::*;

struct Lamp;

enum Input {
    Press,
}

#[state_machine(initial = State::WarmUp)]
impl Lamp {
    #[state]
    fn warm_up(event: &Input) -> Outcome<Self> {
        match event {
            Input::Press => Handled,
        }
    }

    #[state]
    fn warm__up(event: &Input) -> Outcome<Self> {
        match event {
            Input::Press => Handled,
        }
    }
}

fn main() {}
