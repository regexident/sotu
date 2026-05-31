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
            Input::Press => Transition(State::On.into()),
        }
    }

    #[state]
    fn on(event: &Input) -> Outcome<Self> {
        match event {
            Input::Press => Transition(State::Off.into()),
        }
    }
}

fn main() {}
