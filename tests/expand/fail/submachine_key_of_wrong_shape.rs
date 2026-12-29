use sotu::prelude::*;

struct Open;

mod door {
    use super::*;

    #[derive(Event)]
    pub enum Input {
        Open(Open),
    }

    #[derive(Default)]
    pub struct Door;

    #[state_machine(initial = State::Closed, event = event: Input)]
    impl Door {
        #[state]
        fn closed(event: &Input) -> Outcome<Self> {
            match event {
                Input::Open(_) => Handled,
            }
        }
    }
}

#[derive(Event)]
enum Input {
    Open(Open),
}

struct NotAMap;

#[derive(Default)]
struct House {
    door: sotu::Submachine<door::Door>,
}

#[state_machine(initial = State::Idle, event = event: Input, context = u32)]
impl House {
    #[state]
    fn idle(event: &Input) -> Outcome<Self> {
        match event {
            Input::Open(_) => Handled,
        }
    }

    // The child has the context `()`, and the function returns a `u32`.
    fn count(context: &mut u32) -> &mut u32 {
        context
    }

    #[submachine_state(machine = door::Door, field = door, events = NotAMap, context = count)]
    fn hall(event: &Input) -> Outcome<Self> {
        match event {
            Input::Open(_) => Handled,
        }
    }
}

fn main() {}
