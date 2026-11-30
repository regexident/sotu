use sotu::prelude::*;

mod fan {
    use sotu::prelude::*;

    #[derive(Default)]
    pub struct Fan;

    #[state_machine(initial = State::slow())]
    impl Fan {
        #[state(superstate = spinning)]
        fn slow() -> Outcome<Self> {
            Super
        }

        #[state(superstate = spinning)]
        fn fast() -> Outcome<Self> {
            Super
        }

        #[superstate]
        fn spinning() -> Outcome<Self> {
            Handled
        }
    }
}

#[derive(Default)]
pub struct Room {
    fan: fan::Fan,
}

#[state_machine(initial = State::cooling(fan::State::slow()))]
impl Room {
    #[state(superstate = powered)]
    fn lit() -> Outcome<Self> {
        Super
    }

    /// The fan keeps its storage between activations.
    #[submachine(machine = fan::Fan, field = fan, name = Cooling, superstate = powered)]
    fn cool() -> Outcome<Self> {
        LocalTransition(State::cooling(fan::State::fast()).into(), ())
    }

    #[superstate]
    fn powered() -> Outcome<Self> {
        LocalTransition(State::lit().into(), ())
    }
}

fn main() {
    let mut machine = Room::default().state_machine();

    machine.step(&mut ());
}
