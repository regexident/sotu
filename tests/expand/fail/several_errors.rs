use sotu::prelude::*;

struct Lamp;

enum Input {
    Press,
}

#[state_machine(speed = 3, recovery = recover)]
impl Lamp {
    #[state(exit = leave)]
    fn off(self, event: &Input) -> Outcome<Self> {
        match event {
            Input::Press => Transition(State::On { count: 0 }.into()),
        }
    }

    #[state(entry = warm_up)]
    fn on(event: &Input, count: &mut u32) -> Outcome<Self> {
        match event {
            Input::Press => Transition(State::Off.into()),
        }
    }

    #[state]
    fn off_(event: &Input) -> Outcome<Self> {
        match event {
            Input::Press => Handled,
        }
    }
}

fn main() {}
