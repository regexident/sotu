use sotu::prelude::*;

pub(crate) struct Switch;

#[state_machine(initial = State::off(), visibility = pub(crate))]
impl Switch {
    #[state(superstate = wired)]
    fn off() -> Outcome<Self> {
        Transition(State::on().into(), ())
    }

    #[state(superstate = wired)]
    fn on() -> Outcome<Self> {
        Super
    }

    #[superstate(initial = State::off())]
    fn wired() -> Outcome<Self> {
        Handled
    }
}

fn main() {
    let mut machine = Switch.state_machine();

    machine.step(&mut ());
}
