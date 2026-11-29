use sotu::prelude::*;

struct Lamp;

#[state_machine(initial = State::a())]
impl Lamp {
    #[state(bogus)]
    fn a() -> Outcome<Self> {
        Handled
    }
}

fn main() {}
