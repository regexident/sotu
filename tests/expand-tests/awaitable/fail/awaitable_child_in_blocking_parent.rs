use sotu::prelude::*;

mod door {
    use sotu::prelude::*;

    #[derive(Default)]
    pub struct Door;

    #[state_machine(initial = State::closed(), awaitable)]
    impl Door {
        #[state]
        fn closed() -> Outcome<Self> {
            Handled
        }
    }
}

#[derive(Default)]
pub struct Hall {
    door: Option<door::Door>,
}

#[state_machine(initial = State::idle())]
impl Hall {
    #[state]
    fn idle() -> Outcome<Self> {
        Transition(Superstate::loading().into(), ())
    }

    #[submachine(machine = door::Door, field = door)]
    fn loading() -> Outcome<Self> {
        Handled
    }
}

fn main() {}
