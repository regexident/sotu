use sotu::prelude::*;

struct Lamp;

struct Entry;

#[state_machine(initial = State::a())]
impl Lamp {
    #[state]
    fn a() -> Outcome<Self> {
        Handled
    }

    #[entry_point_handler]
    fn enter(entry_point: Entry) -> (StateTarget<Self>, ()) {
        (State::a().into(), ())
    }
}

fn main() {}
