#![cfg(feature = "async")]

mod common;

use common::trace;
use futures::executor::block_on;
use sotu::awaitable::InitializedStateMachine;
use sotu::prelude::*;

// MARK: Door

mod door {
    use sotu::prelude::*;

    use super::trace;

    pub struct Door {
        pub creaks: u32,
    }

    impl Default for Door {
        fn default() -> Self {
            trace::record("door created");

            Door { creaks: 0 }
        }
    }

    impl Drop for Door {
        fn drop(&mut self) {
            trace::record("door dropped");
        }
    }

    #[derive(Event)]
    pub enum Event {}

    pub enum DoorEffect {
        Creak,
    }

    pub enum DoorEntry {
        Ajar,
    }

    #[state_machine(
        initial = State::opened(),
        entry_point = DoorEntry,
        effect = DoorEffect,
        awaitable
    )]
    impl Door {
        #[entry_point_handler]
        fn enter(entry_point: DoorEntry) -> (StateTarget<Self>, DoorEffect) {
            match entry_point {
                DoorEntry::Ajar => (State::ajar().into(), DoorEffect::Creak),
            }
        }

        #[state(entry_action = enter_opened)]
        fn opened(event: &Event) -> Outcome<Self> {
            match *event {}
        }

        #[state(entry_action = enter_ajar, exit_action = exit_ajar)]
        fn ajar(event: &Event) -> Outcome<Self> {
            match *event {}
        }

        #[action]
        fn enter_opened() {
            trace::record("door enter opened");
        }

        #[action]
        fn enter_ajar() {
            trace::record("door enter ajar");
        }

        #[action]
        fn exit_ajar() {
            trace::record("door exit ajar");
        }

        #[effect_handler]
        fn apply(&mut self, effect: &DoorEffect) {
            match effect {
                DoorEffect::Creak => {
                    self.creaks += 1;
                    trace::record("door entry effect ajar");
                }
            }
        }
    }
}

// MARK: Hall

mod hall {
    use sotu::prelude::*;

    use super::{door, trace};

    #[derive(Default)]
    pub struct Hall {
        pub door: Option<door::Door>,
    }

    pub struct Enter;

    pub struct Reenter;

    pub struct Relocal;

    #[derive(Event)]
    pub enum Event {
        Enter(Enter),
        Reenter(Reenter),
        Relocal(Relocal),
    }

    pub enum Effect {
        Moved,
    }

    #[state_machine(initial = State::outside(), effect = Effect, awaitable)]
    impl Hall {
        #[effect_handler]
        fn apply(effect: &Effect) {
            trace::record(match effect {
                Effect::Moved => "effect moved",
            });
        }

        #[state(exit_action = exit_outside)]
        fn outside(event: &Event) -> Outcome<Self> {
            match event {
                Event::Enter(_) => Transition(
                    Superstate::doorway_via(door::DoorEntry::Ajar).into(),
                    Effect::Moved,
                ),
                Event::Reenter(_) => Super,
                Event::Relocal(_) => Super,
            }
        }

        #[submachine(
            machine = door::Door,
            field = door,
            entry_action = enter_doorway,
            exit_action = exit_doorway
        )]
        fn doorway(event: &Event) -> Outcome<Self> {
            match event {
                Event::Enter(_) => Super,
                Event::Reenter(_) => Transition(
                    Superstate::doorway_via(door::DoorEntry::Ajar).into(),
                    Effect::Moved,
                ),
                Event::Relocal(_) => LocalTransition(
                    Superstate::doorway_via(door::DoorEntry::Ajar).into(),
                    Effect::Moved,
                ),
            }
        }

        #[action]
        fn exit_outside() {
            trace::record("exit outside");
        }

        #[action]
        fn enter_doorway() {
            trace::record("doorway enter");
        }

        #[action]
        fn exit_doorway() {
            trace::record("doorway exit");
        }
    }
}

// MARK: Helpers

/// Return an initialized `Hall` whose door is ajar, with an empty trace.
fn doorway_machine() -> InitializedStateMachine<hall::Hall> {
    let mut machine = block_on(
        hall::Hall::default()
            .uninitialized_state_machine()
            .init(&mut ()),
    );

    block_on(machine.handle(hall::Enter, &mut ()));
    trace::take();

    machine
}

// MARK: Tests

#[test]
fn mount_handler_transition_into_own_entry_point_recreates_instance() {
    let mut machine = doorway_machine();

    block_on(machine.handle(hall::Reenter, &mut ()));

    assert_eq!(
        trace::take(),
        [
            "door exit ajar",
            "doorway exit",
            "door dropped",
            "effect moved",
            "door created",
            "doorway enter",
            "door entry effect ajar",
            "door enter ajar",
        ]
    );
    assert!(matches!(
        machine.state(),
        hall::State::Doorway(door::State::Ajar {})
    ));
    assert_eq!(machine.door.as_ref().map(|door| door.creaks), Some(1));
}

#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "local transition to its own source")]
fn mount_handler_local_transition_into_own_entry_point_panics() {
    let mut machine = doorway_machine();

    block_on(machine.handle(hall::Relocal, &mut ()));
}

#[cfg(not(debug_assertions))]
#[test]
fn mount_handler_local_transition_into_own_entry_point_behaves_externally() {
    let mut machine = doorway_machine();

    block_on(machine.handle(hall::Relocal, &mut ()));

    assert_eq!(
        trace::take(),
        [
            "door exit ajar",
            "doorway exit",
            "door dropped",
            "effect moved",
            "door created",
            "doorway enter",
            "door entry effect ajar",
            "door enter ajar",
        ]
    );
    assert_eq!(machine.door.as_ref().map(|door| door.creaks), Some(1));
}
