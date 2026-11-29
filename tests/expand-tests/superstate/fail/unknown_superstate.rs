use sotu::prelude::*;

struct Lamp;

#[state_machine(initial = State::on())]
impl Lamp {
    #[state(superstate = group)]
    fn on() -> Outcome<Self> {
        Super
    }

    #[superstate(superstate = missing)]
    fn group() -> Outcome<Self> {
        Super
    }
}

fn main() {}
