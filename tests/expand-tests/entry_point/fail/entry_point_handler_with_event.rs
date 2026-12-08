use sotu::prelude::*;

struct Lamp;

struct Entry;

#[state_machine(initial = State::a(), entry_point = Entry)]
impl Lamp {
    #[state]
    fn a() -> Outcome<Self> {
        Handled
    }

    #[entry_point_handler]
    fn enter(entry_point: Entry, event: &()) -> (StateTarget<Self>, ()) {
        (State::a().into(), ())
    }
}

fn main() {}
