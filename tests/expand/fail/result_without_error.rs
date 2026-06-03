use sotu::prelude::*;

struct Lamp;

struct Broken;

enum Input {
    Press,
}

#[state_machine(initial = State::Off)]
impl Lamp {
    #[state]
    fn off(event: &Input) -> Result<Outcome<Self>, Broken> {
        match event {
            Input::Press => Ok(Handled),
        }
    }
}

fn main() {}
