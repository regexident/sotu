use sotu::prelude::*;

struct Lamp;

#[state_machine(initial = State::on())]
impl Lamp {
    #[state]
    fn on<T>() -> Outcome<Self> {
        Handled
    }
}

fn main() {}
