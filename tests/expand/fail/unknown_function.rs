use sotu::prelude::*;

struct Lamp;

enum Input {
    Press,
}

#[state_machine(initial = State::Off)]
impl Lamp {
    #[state(entry = warm_up)]
    fn off(event: &Input) -> Outcome<Self> {
        match event {
            Input::Press => Handled,
        }
    }
}

fn main() {}
