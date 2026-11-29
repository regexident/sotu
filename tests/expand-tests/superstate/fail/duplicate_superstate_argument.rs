use sotu::prelude::*;

struct Lamp;

#[state_machine(initial = State::a())]
impl Lamp {
    #[state]
    fn a() -> Outcome<Self> {
        Handled
    }

    #[superstate(initial = State::a(), initial = State::a())]
    fn powered() -> Outcome<Self> {
        Handled
    }
}

fn main() {}
