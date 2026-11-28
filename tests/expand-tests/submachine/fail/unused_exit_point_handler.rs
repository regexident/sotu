use sotu::prelude::*;

mod door {
    use sotu::prelude::*;

    pub enum DoorExit {
        Closed,
    }

    #[derive(Default)]
    pub struct Door;

    #[state_machine(initial = State::closed(), exit_point = DoorExit)]
    impl Door {
        #[state]
        fn closed() -> Outcome<State, DoorExit> {
            Transition(Target::ExitPoint(DoorExit::Closed))
        }
    }
}

#[derive(Default)]
pub struct House {
    door: Option<door::Door>,
}

#[state_machine(initial = State::idle())]
impl House {
    #[state]
    fn idle() -> Outcome<State> {
        Transition(Superstate::loading().into())
    }

    #[submachine(machine = door::Door, field = door, exit_point_handler = door_exited)]
    fn loading() -> Outcome<State> {
        Handled
    }

    #[exit_point_handler]
    fn door_exited(exit_point: door::DoorExit) -> Outcome<State> {
        match exit_point {
            door::DoorExit::Closed => Transition(State::idle().into()),
        }
    }

    #[exit_point_handler]
    fn spare_exited(exit_point: door::DoorExit) -> Outcome<State> {
        match exit_point {
            door::DoorExit::Closed => Handled,
        }
    }
}

fn main() {}
