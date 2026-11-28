use sotu::prelude::*;

mod door {
    use sotu::prelude::*;

    pub enum DoorExit {
        Closed,
    }

    #[derive(Default)]
    pub struct Door {
        pub openings: u32,
    }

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
    visits: u32,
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
    fn door_exited(
        &mut self,
        submachine: &mut door::Door,
        exit_point: door::DoorExit,
    ) -> Outcome<State> {
        self.visits += submachine.openings;

        match exit_point {
            door::DoorExit::Closed => Transition(State::idle().into()),
        }
    }
}

fn main() {}
