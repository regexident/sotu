use sotu::prelude::*;

struct Lamp;

#[state_machine(initial = State::idle())]
impl Lamp {
    #[state]
    fn idle() -> Outcome<Self> {
        Handled
    }

    #[state(name = Idle)]
    fn waiting() -> Outcome<Self> {
        Handled
    }
}

fn main() {}
