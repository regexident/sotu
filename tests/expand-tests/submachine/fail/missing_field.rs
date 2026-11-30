use sotu::prelude::*;

mod door {
    use sotu::prelude::*;

    #[derive(Default)]
    pub struct Door;

    #[state_machine(initial = State::closed())]
    impl Door {
        #[state]
        fn closed() -> Outcome<Self> {
            Handled
        }
    }
}

#[derive(Default)]
pub struct House {
    door: Option<door::Door>,
}

#[state_machine(initial = State::idle())]
impl House {
    #[state]
    fn idle() -> Outcome<Self> {
        Transition(Superstate::loading().into(), ())
    }

    #[submachine(machine = door::Door)]
    fn loading() -> Outcome<Self> {
        Handled
    }
}

fn main() {}
