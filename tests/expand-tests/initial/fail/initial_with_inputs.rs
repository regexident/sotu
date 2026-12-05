use sotu::prelude::*;

struct Lamp;

#[state_machine(initial = start)]
impl Lamp {
    #[state]
    fn a() -> Outcome<Self> {
        Handled
    }

    #[initial]
    fn start(&mut self) -> (StateTarget<Self>, ()) {
        (State::a().into(), ())
    }
}

fn main() {}
