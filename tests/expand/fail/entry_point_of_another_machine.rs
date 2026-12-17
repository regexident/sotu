use sotu::prelude::*;

#[derive(Copy, Clone)]
enum Entry {
    Ajar,
}

#[derive(Copy, Clone)]
enum Other {
    Ajar,
}

struct Knock;

mod door {
    use super::*;

    #[derive(Event)]
    pub enum Input {
        Knock(Knock),
    }

    #[derive(Default)]
    pub struct Door;

    #[state_machine(initial = State::Closed, event = event: Input, entry_point = Entry)]
    impl Door {
        #[state]
        fn closed(event: &Input) -> Outcome<Self> {
            match event {
                Input::Knock(_) => Handled,
            }
        }

        #[state]
        fn ajar(event: &Input) -> Outcome<Self> {
            match event {
                Input::Knock(_) => Handled,
            }
        }

        #[entry_point]
        fn enter(entry: Entry) -> Target<Self> {
            match entry {
                Entry::Ajar => State::Ajar.into(),
            }
        }
    }
}

#[derive(Event)]
enum Input {
    Knock(Knock),
}

#[derive(Default)]
struct Hall {
    door: sotu::Submachine<door::Door>,
}

#[state_machine(initial = State::Lobby, event = event: Input)]
impl Hall {
    #[state]
    fn lobby(event: &Input) -> Outcome<Self> {
        match event {
            Input::Knock(_) => Transition(State::doorway_via(Other::Ajar)),
        }
    }

    #[submachine_state(machine = door::Door, field = door)]
    fn doorway(event: &Input) -> Outcome<Self> {
        match event {
            Input::Knock(_) => Handled,
        }
    }
}

fn main() {}
