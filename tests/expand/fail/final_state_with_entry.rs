use sotu::prelude::*;

struct Lamp;

enum Input {
    Press,
}

#[state_machine(initial = State::Off)]
impl Lamp {
    #[state]
    fn off(event: &Input) -> Outcome<Self> {
        match event {
            Input::Press => Transition(State::Broken.into()),
        }
    }

    #[final_state(entry = report)]
    fn broken() {}

    fn report() {}
}

fn main() {}
