use sotu::prelude::*;

pub enum Event {
    Next,
}

pub enum Other {
    Next,
}

struct Lamp;

#[state_machine(initial = State::on())]
impl Lamp {
    #[state]
    fn on(event: &Event) -> Outcome<Self> {
        Handled
    }

    #[state]
    fn off(event: &Other) -> Outcome<Self> {
        Handled
    }
}

fn main() {}
