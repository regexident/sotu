use sotu::prelude::*;

enum Input {
    Press,
}

pub mod fan {
    use sotu::prelude::*;

    pub struct Fan;

    #[state_machine(initial = State::Spinning, event = super::Input)]
    impl Fan {
        #[state]
        fn spinning(event: &super::Input) -> Outcome<Self> {
            match event {
                super::Input::Press => Handled,
            }
        }
    }
}

struct Lamp;

#[state_machine(initial = State::Off)]
impl Lamp {
    #[state]
    fn off(event: &Input) -> Outcome<Self> {
        match event {
            Input::Press => Transition(Target::from(fan::State::Spinning)),
        }
    }
}

fn main() {}
