use sotu::prelude::*;

struct Lamp;

#[state_machine(initial = State::a())]
impl Lamp {
    #[state]
    fn a() -> Outcome<Self> {
        Handled
    }

    #[initial]
    fn start() -> (StateTarget<Self>, ()) {
        (State::a().into(), ())
    }
}

fn main() {}
