use sotu::prelude::*;

mod door {
    use sotu::prelude::*;

    #[derive(Default)]
    pub struct Door {
        pub creaks: u32,
    }

    pub struct Push;

    #[derive(Event)]
    pub enum Event {
        Push(Push),
    }

    pub enum Effect {
        Creak,
    }

    #[state_machine(initial = State::closed(), effect = Effect)]
    impl Door {
        #[effect_handler]
        fn apply(&mut self, effect: &Effect) {
            match effect {
                Effect::Creak => self.creaks += 1,
            }
        }

        #[state]
        fn closed(event: &Event) -> Outcome<Self> {
            match event {
                Event::Push(_) => Transition(State::closed().into(), Effect::Creak),
            }
        }
    }
}

pub struct Leave;

#[derive(Event)]
pub enum Event {
    Push(door::Push),
    Leave(Leave),
}

pub enum Effect {
    Count,
}

#[derive(Default)]
pub struct House {
    visits: u32,
    door: Option<door::Door>,
}

/// The house and its door each declare an effect type of their own.
#[state_machine(initial = Superstate::loading(), effect = Effect)]
impl House {
    #[effect_handler]
    fn apply(&mut self, effect: &Effect) {
        match effect {
            Effect::Count => self.visits += 1,
        }
    }

    #[submachine(machine = door::Door, field = door)]
    fn loading(event: &Event) -> Outcome<Self> {
        match event {
            Event::Leave(_) => Transition(State::idle().into(), Effect::Count),
            Event::Push(_) => Handled,
        }
    }

    #[state]
    fn idle() -> Outcome<Self> {
        Handled
    }
}

fn main() {
    let mut machine = House::default().state_machine();

    machine.handle(door::Push, &mut ());
    machine.handle(Leave, &mut ());
}
