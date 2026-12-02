use sotu::prelude::*;

struct Lamp;

struct Log;

#[state_machine(initial = State::a())]
impl Lamp {
    #[state]
    fn a() -> Outcome<Self> {
        Handled
    }

    #[effect_handler]
    fn apply(effect: &Log) {}
}

fn main() {}
