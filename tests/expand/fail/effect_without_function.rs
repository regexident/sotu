use sotu::prelude::*;

struct Lamp;

struct Heating;

enum Input {
    Press,
}

#[state_machine(initial = State::Off, effect = Heating)]
impl Lamp {
    #[state]
    fn off(event: &Input) -> Outcome<Self> {
        match event {
            Input::Press => Handled,
        }
    }
}

fn main() {}
