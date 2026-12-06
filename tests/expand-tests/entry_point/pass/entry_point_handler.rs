use sotu::prelude::*;

#[derive(Default)]
struct Gate {
    creaks: u32,
}

enum Side {
    Open,
}

enum Effect {
    Creak,
}

/// The input of the entry point handler is renamed by `entry_point_identifier`.
#[state_machine(
    initial = State::closed(),
    entry_point = Side,
    entry_point_identifier = side,
    effect = Effect
)]
impl Gate {
    #[entry_point_handler]
    fn enter(side: Side) -> (StateTarget<Self>, Effect) {
        match side {
            Side::Open => (State::open().into(), Effect::Creak),
        }
    }

    #[effect_handler]
    fn apply(&mut self, effect: &Effect) {
        match effect {
            Effect::Creak => self.creaks += 1,
        }
    }

    #[state]
    fn closed() -> Outcome<Self> {
        Handled
    }

    #[state]
    fn open() -> Outcome<Self> {
        Handled
    }
}

fn main() {
    let mut machine = Gate::default().state_machine();

    machine.step(&mut ());
}
