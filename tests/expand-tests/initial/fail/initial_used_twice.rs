use sotu::prelude::*;

struct Lamp;

#[state_machine(initial = start)]
impl Lamp {
    #[state]
    fn a() -> Outcome<Self> {
        Handled
    }

    #[superstate(initial = start)]
    fn group() -> Outcome<Self> {
        Super
    }

    #[initial]
    fn start() -> (StateTarget<Self>, ()) {
        (State::a().into(), ())
    }
}

fn main() {}
