use sotu::prelude::*;

struct Lamp;

struct Entry;

#[state_machine(initial = State::a(), entry_point = Entry)]
impl Lamp {
    #[state]
    fn a() -> Outcome<Self> {
        Handled
    }
}

fn main() {}
