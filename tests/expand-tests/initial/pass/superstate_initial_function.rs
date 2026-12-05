use sotu::prelude::*;

struct Lamp<const WATTS: u32>;

enum Log {
    Powered,
}

#[state_machine(initial = State::off(), effect = Log)]
impl<const WATTS: u32> Lamp<WATTS> {
    #[initial]
    fn powered_initial() -> (StateTarget<Self>, Log) {
        (State::on().into(), Log::Powered)
    }

    #[superstate(initial = powered_initial)]
    fn powered() -> Outcome<Self> {
        Super
    }

    #[superstate(initial = State::off())]
    fn unpowered() -> Outcome<Self> {
        Super
    }

    #[state(superstate = unpowered)]
    fn off() -> Outcome<Self> {
        Handled
    }

    #[state(superstate = powered)]
    fn on() -> Outcome<Self> {
        Handled
    }

    #[state(superstate = powered)]
    fn dimmed() -> Outcome<Self> {
        Handled
    }

    #[effect_handler]
    fn apply(effect: &Log) {}
}

fn main() {}
