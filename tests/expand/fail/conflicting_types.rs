use sotu::prelude::*;

struct Lamp;

enum Input {
    Press,
}

#[state_machine(initial = State::Counting { count: 0 })]
impl Lamp {
    #[state(exit = finish)]
    fn counting(event: &Input, count: &mut u32) -> Outcome<Self> {
        match event {
            Input::Press => Handled,
        }
    }

    fn finish(count: &u64) {}
}

fn main() {}
