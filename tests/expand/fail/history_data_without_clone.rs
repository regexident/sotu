use sotu::prelude::*;

struct Lamp;

struct Reading(u8);

enum Input {
    Press,
}

#[state_machine(initial = State::Off)]
impl Lamp {
    #[state]
    fn off(event: &Input) -> Outcome<Self> {
        match event {
            Input::Press => Transition(Target::history(CompositeState::On)),
        }
    }

    #[composite_state(initial = State::Dim { reading: Reading(0) }, history = deep)]
    fn on(event: &Input) -> Outcome<Self> {
        match event {
            Input::Press => Transition(State::Off.into()),
        }
    }

    #[state(parent = on)]
    fn dim(event: &Input, reading: &mut Reading) -> Outcome<Self> {
        match event {
            Input::Press => {
                reading.0 += 1;

                Handled
            }
        }
    }
}

fn main() {}
