use futures::executor::block_on;
use sotu::prelude::*;
use sotu_test_door::Door;

// MARK: Porch

/// An awaitable parent in a third crate that enters the blocking door of
/// another crate through its entry point.
#[derive(Default)]
struct Porch {
    door: Option<Door>,
}

struct Arrive;

#[derive(Event)]
enum Event {
    Open(sotu_test_door::Open),
    Close(sotu_test_door::Close),
    Tick(sotu_test_door::Tick),
    Arrive(Arrive),
}

#[state_machine(initial = State::outside(), awaitable)]
impl Porch {
    #[state]
    fn outside(event: &Event) -> Outcome<Self> {
        match event {
            Event::Arrive(_) => Transition(
                Superstate::doorway_via(sotu_test_door::DoorEntry::Ajar).into(),
                (),
            ),
            _ => Super,
        }
    }

    #[submachine(machine = Door, field = door, exit_point_handler = door_exited)]
    fn doorway() -> Outcome<Self> {
        Super
    }

    #[exit_point_handler]
    fn door_exited(exit_point: sotu_test_door::DoorExit) -> Outcome<Self> {
        match exit_point {
            sotu_test_door::DoorExit::Closed => Transition(State::outside().into(), ()),
        }
    }
}

// MARK: Tests

#[test]
fn door_via_enters_the_cross_crate_door_from_an_awaitable_parent() {
    let mut machine = Porch::default().state_machine();

    block_on(machine.handle(Arrive, &mut ()));

    assert_eq!(
        machine.door.as_ref().map(|door| door.entries.clone()),
        Some(vec!["door entry effect ajar", "door enter ajar"])
    );
    assert_eq!(machine.door.as_ref().map(|door| door.openings), Some(0));
}
