use sotu::prelude::*;

struct Lamp;

struct Log;

#[state_machine(initial = State::off(), effect = Log)]
impl Lamp {
    #[superstate(initial = State::on())]
    fn powered() -> Outcome<Self> {
        Super
    }

    #[state]
    fn off() -> Outcome<Self> {
        Handled
    }

    #[state(superstate = powered)]
    fn on() -> Outcome<Self> {
        Handled
    }

    #[effect_handler]
    fn apply(effect: &Log) {}
}

fn main() {}
