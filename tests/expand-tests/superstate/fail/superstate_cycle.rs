use sotu::prelude::*;

struct Lamp;

#[state_machine(initial = State::on())]
impl Lamp {
    #[state(superstate = first)]
    fn on() -> Outcome<Self> {
        Super
    }

    #[superstate(superstate = second)]
    fn first() -> Outcome<Self> {
        Super
    }

    #[superstate(superstate = first)]
    fn second() -> Outcome<Self> {
        Super
    }
}

fn main() {}
