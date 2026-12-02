use sotu::prelude::*;

struct Lamp;

struct Log;

#[state_machine(initial = State::a(), effect = Log)]
impl Lamp {
    #[state]
    fn a() -> Outcome<Self> {
        Handled
    }

    #[effect_handler]
    fn apply<T>(effect: &Log) {}
}

fn main() {}
