use sotu::prelude::*;

#[derive(Default)]
pub struct Lamp;

#[state_machine(initial = State::off())]
impl Lamp {
    #[state]
    fn off(exit_point: &mut bool) -> Outcome<Self> {
        *exit_point = true;

        Handled
    }
}

fn main() {}
