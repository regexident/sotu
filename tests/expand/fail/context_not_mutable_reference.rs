use sotu::prelude::*;

struct Lamp;

struct Log;

enum Input {
    Press,
}

#[state_machine(initial = State::Off, context = Log)]
impl Lamp {
    #[state]
    fn off(event: &Input, context: &Log) -> Outcome<Self> {
        match event {
            Input::Press => Handled,
        }
    }
}

fn main() {}
