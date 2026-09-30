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
            Input::Press => Transition(Target::history(CompositeState::On)),
        }
    }

    #[composite_state(initial = State::Dim, history = recent)]
    fn on(event: &Input) -> Outcome<Self> {
        match event {
            Input::Press => Transition(State::Off.into()),
        }
    }

    #[state(parent = on)]
    fn dim(event: &Input) -> Outcome<Self> {
        match event {
            Input::Press => Handled,
        }
    }
}

fn main() {}
