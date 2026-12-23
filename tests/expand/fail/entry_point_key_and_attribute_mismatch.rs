use sotu::prelude::*;

struct Open;

enum Entry {
    Ajar,
}

#[derive(Event)]
enum Input {
    Open(Open),
}

mod keyed {
    use super::*;

    #[derive(Default)]
    struct Door;

    #[state_machine(initial = State::Closed, event = event: Input, entry_point = Entry)]
    impl Door {
        #[state]
        fn closed(event: &Input) -> Outcome<Self> {
            match event {
                Input::Open(_) => Handled,
            }
        }
    }
}

mod marked {
    use super::*;

    #[derive(Default)]
    struct Door;

    #[state_machine(initial = State::Closed, event = event: Input)]
    impl Door {
        #[state]
        fn closed(event: &Input) -> Outcome<Self> {
            match event {
                Input::Open(_) => Handled,
            }
        }

        #[entry_point]
        fn enter(entry: Entry) -> Target<Self> {
            match entry {
                Entry::Ajar => State::Closed.into(),
            }
        }
    }
}

mod twice {
    use super::*;

    #[derive(Default)]
    struct Door;

    #[state_machine(initial = State::Closed, event = event: Input, entry_point = Entry)]
    impl Door {
        #[state]
        fn closed(event: &Input) -> Outcome<Self> {
            match event {
                Input::Open(_) => Handled,
            }
        }

        #[entry_point]
        fn first(entry: Entry) -> Target<Self> {
            match entry {
                Entry::Ajar => State::Closed.into(),
            }
        }

        #[entry_point]
        fn second(entry: Entry) -> Target<Self> {
            match entry {
                Entry::Ajar => State::Closed.into(),
            }
        }
    }
}

fn main() {}
