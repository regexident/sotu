use sotu::prelude::*;

struct Lamp;

enum Input {
    Press,
}

#[state_machine]
impl Lamp {
    #[state]
    fn off(event: &Input) -> Outcome<Self> {
        match event {
            Input::Press => Handled,
        }
    }
}

fn main() {}
