use sotu::prelude::*;

struct Lamp;

struct Log;

struct Event;

#[state_machine(initial = State::a(), effect = Log)]
impl Lamp {
    #[state]
    fn a() -> Outcome<Self> {
        Handled
    }

    #[effect_handler]
    fn apply(effect: &Log, event: &Event) {}
}

fn main() {}
