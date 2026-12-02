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
    fn apply(effect: &Log) {}

    #[effect_handler]
    fn repeat(effect: &Log) {}
}

fn main() {}
