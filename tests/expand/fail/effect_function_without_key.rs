use sotu::prelude::*;

struct Lamp;

struct Heating;

enum Input {
    Press,
}

#[state_machine(initial = State::Off)]
impl Lamp {
    #[state]
    fn off(event: &Input) -> Outcome<Self> {
        match event {
            Input::Press => Handled,
        }
    }

    #[effect]
    fn apply(heating: Heating) {}
}

fn main() {}
