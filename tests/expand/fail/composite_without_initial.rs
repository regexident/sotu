use sotu::prelude::*;

struct Lamp;

enum Input {
    Press,
}

#[state_machine(initial = State::Off)]
impl Lamp {
    #[composite_state]
    fn on(event: &Input) -> Outcome<Self> {
        match event {
            Input::Press => Handled,
        }
    }

    #[state(parent = on)]
    fn off(event: &Input) -> Outcome<Self> {
        match event {
            Input::Press => Handled,
        }
    }
}

fn main() {}
