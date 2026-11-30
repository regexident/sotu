use sotu::prelude::*;

pub enum Event {
    Press,
    Finish,
}

pub enum Done {
    Finished,
}

#[derive(Default)]
pub struct Button {
    pub presses: u32,
}

#[state_machine(initial = State::idle(), exit_point = Done, awaitable)]
impl Button {
    #[state(entry_action = count)]
    fn idle(event: &Event) -> Outcome<Self> {
        match event {
            Event::Press => Transition(State::idle().into(), ()),
            Event::Finish => Transition(Target::ExitPoint(Done::Finished), ()),
        }
    }

    #[action]
    fn count(&mut self) {
        self.presses += 1;
    }
}

fn main() {
    let _machine = Button::default().state_machine();
}
