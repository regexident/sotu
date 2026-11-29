use sotu::prelude::*;

struct Lamp;

#[state_machine(initial = State::on())]
impl Lamp {
    #[state(entry_action = prepare)]
    fn on() -> Outcome<Self> {
        Handled
    }

    #[action]
    fn prepare<T>() {}
}

fn main() {}
