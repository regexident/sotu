use sotu::prelude::*;

mod pump {
    use sotu::prelude::*;

    #[derive(Default)]
    pub struct Pump {
        pub transitions: u32,
    }

    #[state_machine(
        initial = State::off(),
        before_transition = Self::count,
        after_transition = Self::count
    )]
    impl Pump {
        fn count(&mut self, _source: &State, _target: &State) {
            self.transitions += 1;
        }

        #[state]
        fn off() -> Outcome<Self> {
            Transition(State::on().into(), ())
        }

        #[state]
        fn on() -> Outcome<Self> {
            Transition(State::off().into(), ())
        }
    }
}

#[derive(Default)]
pub struct Station {
    pump: Option<pump::Pump>,
}

#[state_machine(initial = Superstate::pumping())]
impl Station {
    #[submachine(machine = pump::Pump, field = pump)]
    fn pumping() -> Outcome<Self> {
        Handled
    }

    #[state]
    fn closed() -> Outcome<Self> {
        Handled
    }
}

fn main() {
    let mut machine = Station::default().state_machine();

    machine.step(&mut ());
}
