use sotu::prelude::*;

struct Lamp;

#[state_machine]
impl Lamp {
    #[state]
    fn a() -> Outcome<Self> {
        Handled
    }
}

fn main() {}
