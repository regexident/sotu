use sotu::prelude::*;

struct Lamp;

#[state_machine(initial = start)]
impl Lamp {
    #[state]
    fn a() -> Outcome<Self> {
        Handled
    }

    #[initial]
    async fn start() -> (StateTarget<Self>, ()) {
        (State::a().into(), ())
    }
}

fn main() {}
