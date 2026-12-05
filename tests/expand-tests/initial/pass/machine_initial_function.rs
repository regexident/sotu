use sotu::prelude::*;

struct Lamp;

enum Log {
    Booted,
}

#[state_machine(initial = start, effect = Log)]
impl Lamp {
    #[initial]
    fn start() -> (StateTarget<Self>, Log) {
        (State::off().into(), Log::Booted)
    }

    #[state]
    fn off() -> Outcome<Self> {
        Handled
    }

    #[effect_handler]
    fn apply(effect: &Log) {}
}

fn main() {}
