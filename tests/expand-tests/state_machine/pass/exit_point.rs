use sotu::prelude::*;

pub struct Finisher;

pub enum Done {
    Finished,
}

#[state_machine(initial = State::running(), exit_point = Done)]
impl Finisher {
    #[state(superstate = group)]
    fn running() -> Outcome<Self> {
        Super
    }

    #[superstate]
    fn group() -> Outcome<Self> {
        Transition(Target::ExitPoint(Done::Finished), ())
    }
}

fn main() {
    let mut machine = Finisher.state_machine();

    machine.step(&mut ());
}
