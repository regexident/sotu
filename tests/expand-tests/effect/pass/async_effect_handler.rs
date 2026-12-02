use sotu::prelude::*;

pub struct Log(pub &'static str);

#[derive(Default)]
pub struct Lamp {
    entries: Vec<&'static str>,
}

/// The effect handler is the only `async` item, which makes the machine
/// awaitable.
#[state_machine(initial = State::idle(), effect = Log)]
impl Lamp {
    #[effect_handler]
    async fn apply(&mut self, effect: &Log) {
        self.entries.push(effect.0);
    }

    #[state]
    fn idle() -> Outcome<Self> {
        Transition(State::idle().into(), Log("idle"))
    }
}

fn main() {
    let _machine = Lamp::default().state_machine();
}
