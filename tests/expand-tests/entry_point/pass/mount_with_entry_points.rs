use sotu::prelude::*;

mod latch {
    use sotu::prelude::*;

    #[derive(Default)]
    pub struct Latch;

    #[derive(Event)]
    pub enum Event {}

    pub enum Entry {
        Drawn,
    }

    #[state_machine(initial = State::set(), entry_point = Entry)]
    impl Latch {
        #[entry_point_handler]
        fn enter(entry_point: Entry) -> (StateTarget<Self>, ()) {
            match entry_point {
                Entry::Drawn => (State::drawn().into(), ()),
            }
        }

        #[state]
        fn set(event: &Event) -> Outcome<Self> {
            match *event {}
        }

        #[state]
        fn drawn(event: &Event) -> Outcome<Self> {
            match *event {}
        }
    }
}

mod door {
    use sotu::prelude::*;

    use super::latch;

    #[derive(Default)]
    pub struct Door {
        latch: Option<latch::Latch>,
    }

    #[derive(Event)]
    pub enum Event {}

    pub enum Entry {
        Unlatched,
    }

    /// The entry point of the door targets an entry point of its latch.
    #[state_machine(initial = Superstate::latch(), entry_point = Entry)]
    impl Door {
        #[entry_point_handler]
        fn enter(entry_point: Entry) -> (StateTarget<Self>, ()) {
            match entry_point {
                Entry::Unlatched => (Superstate::latch_via(latch::Entry::Drawn), ()),
            }
        }

        #[submachine(machine = latch::Latch, field = latch)]
        fn latch(event: &Event) -> Outcome<Self> {
            match *event {}
        }
    }
}

pub struct Enter;

pub struct Restore;

#[derive(Event)]
pub enum Event {
    Enter(Enter),
    Restore(Restore),
}

#[derive(Default)]
pub struct House {
    door: Option<door::Door>,
}

#[state_machine(initial = State::outside())]
impl House {
    #[state]
    fn outside(event: &Event) -> Outcome<Self> {
        match event {
            Event::Enter(_) => Transition(Superstate::door_via(door::Entry::Unlatched).into(), ()),
            Event::Restore(_) => Transition(
                State::door(door::State::latch(latch::State::drawn())).into(),
                (),
            ),
        }
    }

    #[submachine(machine = door::Door, field = door)]
    fn door() -> Outcome<Self> {
        Super
    }
}

fn main() {
    let mut machine = House::default().state_machine();

    machine.handle(Enter, &mut ());
    machine.handle(Restore, &mut ());
}
