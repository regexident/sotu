use core::convert::Infallible;

use sotu::{Outcome, StateTarget};

struct Blinky {
    toggles: u8,
}

enum State {
    On,
    Off,
}

enum Event {
    Toggle,
}

enum Log {
    Toggled,
}

impl sotu::Machine for Blinky {
    type State = State;
    type ExitPoint = Infallible;
    type Effect = Log;
    type Mounts = ();

    fn initial() -> StateTarget<Self> {
        StateTarget::new(State::On)
    }
}

impl sotu::blocking::IntoStateMachine for Blinky {
    type Event = Event;
    type Context<'ctx, 'data: 'ctx> = ();
    type Superstate<'sub> = ();

    fn call_effect<'ctx, 'data: 'ctx>(&mut self, effect: &Log, _context: &mut ()) {
        match effect {
            Log::Toggled => self.toggles += 1,
        }
    }
}

impl sotu::blocking::State<Blinky> for State {
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Blinky,
        event: &Event,
        _context: &mut (),
    ) -> Outcome<Blinky> {
        let target = match (self, event) {
            (State::On, Event::Toggle) => State::Off,
            (State::Off, Event::Toggle) => State::On,
        };

        Outcome::Transition(StateTarget::new(target).into(), Log::Toggled)
    }
}

fn summarize(decision: &sotu::Decision<Blinky>) -> (usize, bool, bool) {
    (
        decision.handler_depth(),
        decision.target().is_some(),
        decision.is_local(),
    )
}

fn main() {
    let mut blinky = Blinky { toggles: 0 };
    let decision =
        sotu::blocking::StateExt::handle(&mut State::On, &mut blinky, Event::Toggle, &mut ());

    summarize(&decision);
}
