use sotu::prelude::*;

struct Open;

enum Exit {
    Closed,
}

enum Other {
    Closed,
}

#[derive(Event)]
enum Input {
    Open(Open),
}

#[derive(Default)]
struct Door;

#[state_machine(initial = State::Closed, event = event: Input, exit_point = Exit)]
impl Door {
    #[state]
    fn closed(event: &Input) -> Outcome<Self> {
        match event {
            Input::Open(_) => Transition(Target::exit(Other::Closed)),
        }
    }
}

fn main() {}
