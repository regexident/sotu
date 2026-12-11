#![cfg(feature = "serde")]

mod common;

use common::trace;
use proptest::prelude::TestCaseError;
use serde_json::json;
use sotu::prelude::*;
use test_strategy::{Arbitrary, proptest};
use washer::{Close, Ending, Finish, Start, State, Wash, Washer};

mod door {
    use serde::{Deserialize, Serialize};
    use sotu::prelude::*;

    use super::trace;

    /// A child that can only be created through a factory.
    #[derive(Serialize, Deserialize)]
    pub struct Door {
        pub openings: u32,
    }

    pub struct Open;

    pub struct Close;

    #[derive(Event)]
    pub enum Event {
        Open(Open),
        Close(Close),
    }

    #[state_machine(
        initial = State::opened(),
        state(derive(Eq, PartialEq, Debug, Serialize, Deserialize))
    )]
    impl Door {
        #[state(entry_action = enter_opened)]
        fn opened(event: &Event) -> Outcome<Self> {
            match event {
                Event::Open(_) => Handled,
                Event::Close(_) => Transition(State::ajar().into(), ()),
            }
        }

        #[state]
        fn ajar(event: &Event) -> Outcome<Self> {
            match event {
                Event::Open(_) => Transition(State::opened().into(), ()),
                Event::Close(_) => Handled,
            }
        }

        #[action]
        fn enter_opened() {
            trace::record("enter opened");
        }
    }
}

mod washer {
    use serde::{Deserialize, Serialize};
    use sotu::prelude::*;

    use super::{door, trace};

    pub use door::{Close, Open};

    pub struct Start;

    pub struct Wash;

    pub struct Finish;

    #[derive(Eq, PartialEq, Debug, Serialize, Deserialize)]
    pub enum Ending {
        Done,
    }

    #[derive(Event)]
    pub enum Event {
        Start(Start),
        Wash(Wash),
        Finish(Finish),
        Open(Open),
        Close(Close),
    }

    #[derive(Default, Serialize, Deserialize)]
    pub struct Washer {
        pub factory_calls: u32,
        pub door: Option<door::Door>,
    }

    #[state_machine(
        initial = State::idle(),
        exit_point = Ending,
        state(derive(Eq, PartialEq, Debug, Serialize, Deserialize))
    )]
    impl Washer {
        #[state]
        fn idle(event: &Event) -> Outcome<Self> {
            match event {
                Event::Start(_) => Transition(Superstate::loading().into(), ()),
                _ => Super,
            }
        }

        #[submachine(
            machine = door::Door,
            field = door,
            factory = Self::make_door,
            entry_action = enter_loading
        )]
        fn loading(event: &Event) -> Outcome<Self> {
            match event {
                Event::Wash(_) => Transition(State::washing().into(), ()),
                _ => Super,
            }
        }

        #[state(entry_action = enter_washing)]
        fn washing(event: &Event) -> Outcome<Self> {
            match event {
                Event::Finish(_) => Transition(Target::ExitPoint(Ending::Done), ()),
                _ => Super,
            }
        }

        fn make_door(&mut self, _context: &mut ()) -> door::Door {
            self.factory_calls += 1;

            door::Door { openings: 0 }
        }

        #[action]
        fn enter_loading() {
            trace::record("enter loading");
        }

        #[action]
        fn enter_washing() {
            trace::record("enter washing");
        }
    }
}

/// A hand-written machine with the top-level leaf `Start` and the leaf `Leaf`
/// inside the superstate `Middle`, which lies inside the superstate `Outer`.
/// Every initial transition has a traced effect.
mod hand_written {
    use serde::{Deserialize, Serialize};
    use sotu::blocking::{IntoStateMachine, State, Superstate};
    use sotu::{Machine, Outcome, StateTarget};

    use super::trace;

    #[derive(Default, Serialize, Deserialize)]
    pub struct Lamp;

    #[derive(Serialize, Deserialize)]
    pub enum LampState {
        Start,
        Leaf,
    }

    #[derive(Eq, PartialEq)]
    pub enum LampSuperstate {
        Outer,
        Middle,
    }

    pub enum Boot {
        Machine,
        Outer,
        Middle,
    }

    impl Machine for Lamp {
        type State = LampState;
        type ExitPoint = ();
        type Effect = Boot;
        type Mounts = ();

        fn initial() -> StateTarget<Self> {
            StateTarget::new(LampState::Start)
        }

        fn initial_effect() -> Option<Boot> {
            Some(Boot::Machine)
        }
    }

    impl IntoStateMachine for Lamp {
        type Event = ();
        type Context<'ctx, 'data: 'ctx> = ();
        type Superstate<'sub> = LampSuperstate;

        fn call_effect<'ctx, 'data: 'ctx>(&mut self, effect: &Boot, _context: &mut ()) {
            trace::record(match effect {
                Boot::Machine => "machine initial effect",
                Boot::Outer => "outer initial effect",
                Boot::Middle => "middle initial effect",
            });
        }
    }

    impl State<Lamp> for LampState {
        fn call_handler<'ctx, 'data: 'ctx>(
            &mut self,
            _shared_storage: &mut Lamp,
            _event: &(),
            _context: &mut (),
        ) -> Outcome<Lamp> {
            Outcome::Handled
        }

        fn call_entry_action<'ctx, 'data: 'ctx>(
            &mut self,
            _shared_storage: &mut Lamp,
            _context: &mut (),
        ) {
            trace::record(match self {
                LampState::Start => "enter start",
                LampState::Leaf => "enter leaf",
            });
        }

        fn superstate(&mut self) -> Option<LampSuperstate> {
            match self {
                LampState::Start => None,
                LampState::Leaf => Some(LampSuperstate::Middle),
            }
        }
    }

    impl Superstate<Lamp> for LampSuperstate {
        fn call_handler<'ctx, 'data: 'ctx>(
            &mut self,
            _shared_storage: &mut Lamp,
            _event: &(),
            _context: &mut (),
        ) -> Outcome<Lamp> {
            Outcome::Super
        }

        fn call_entry_action<'ctx, 'data: 'ctx>(
            &mut self,
            _shared_storage: &mut Lamp,
            _context: &mut (),
        ) {
            trace::record(match self {
                LampSuperstate::Outer => "enter outer",
                LampSuperstate::Middle => "enter middle",
            });
        }

        fn initial_effect(&self) -> Option<Boot> {
            Some(match self {
                LampSuperstate::Outer => Boot::Outer,
                LampSuperstate::Middle => Boot::Middle,
            })
        }

        fn superstate(&mut self) -> Option<LampSuperstate> {
            match self {
                LampSuperstate::Outer => None,
                LampSuperstate::Middle => Some(LampSuperstate::Outer),
            }
        }

        fn same_state(&self, other: &LampSuperstate) -> bool {
            self == other
        }
    }
}

/// A machine whose initial leaf records its completion.
mod kiln {
    use serde::{Deserialize, Serialize};
    use sotu::prelude::*;

    use super::trace;

    #[derive(Serialize, Deserialize)]
    pub struct Kiln;

    #[state_machine(
        initial = State::cold(),
        exit_point = (),
        state(derive(Eq, PartialEq, Debug, Serialize, Deserialize))
    )]
    impl Kiln {
        #[state(completion = cooled)]
        fn cold() -> Outcome<Self> {
            Handled
        }

        #[completion]
        fn cooled() -> Outcome<Self> {
            trace::record("complete");

            Handled
        }
    }
}

/// A leaf of the washer hierarchy, reached through its own event sequence.
#[derive(Copy, Clone, Debug, Arbitrary)]
enum Leaf {
    Idle,
    DoorOpened,
    DoorAjar,
    Washing,
    Finished,
}

fn machine_at(leaf: Leaf) -> StateMachine<Washer> {
    let mut machine = Washer::default().state_machine();

    match leaf {
        Leaf::Idle => {}
        Leaf::DoorOpened => {
            machine.handle(Start, &mut ());
        }
        Leaf::DoorAjar => {
            machine.handle(Start, &mut ());
            machine.handle(Close, &mut ());
        }
        Leaf::Washing => {
            machine.handle(Start, &mut ());
            machine.handle(Wash, &mut ());
        }
        Leaf::Finished => {
            machine.handle(Start, &mut ());
            machine.handle(Wash, &mut ());
            machine.handle(Finish, &mut ());
        }
    }

    trace::take();

    machine
}

#[test]
fn serialized_machine_has_three_fields() -> Result<(), serde_json::Error> {
    let mut machine = Washer::default().state_machine();

    machine.handle(Start, &mut ());

    let value = serde_json::to_value(&machine)?;
    let mut keys: Vec<&str> = value
        .as_object()
        .expect("a machine serializes as an object")
        .keys()
        .map(String::as_str)
        .collect();

    keys.sort_unstable();

    assert_eq!(keys, ["shared_storage", "state", "termination"]);

    let idle = serde_json::to_string(&Washer::default().state_machine())?;

    assert_eq!(
        idle,
        r#"{"shared_storage":{"factory_calls":0,"door":null},"state":{"Idle":{}},"termination":null}"#
    );

    Ok(())
}

#[test]
fn round_trip_keeps_mounted_instance() -> Result<(), serde_json::Error> {
    let mut machine = Washer::default().state_machine();

    machine.handle(Start, &mut ());

    machine
        .inner_mut()
        .door
        .as_mut()
        .expect("entering the mount creates the instance")
        .openings = 4;

    let restored: StateMachine<Washer> = serde_json::from_str(&serde_json::to_string(&machine)?)?;

    assert_eq!(restored.door.as_ref().map(|door| door.openings), Some(4));
    assert_eq!(restored.factory_calls, 1);
    assert_eq!(restored.state(), machine.state());
    assert_eq!(restored.state(), &State::Loading(door::State::Opened {}));

    Ok(())
}

#[test]
fn initializing_deserialized_machine_skips_factory_for_filled_field()
-> Result<(), serde_json::Error> {
    let mut machine = Washer::default().state_machine();

    machine.handle(Start, &mut ());

    let value = serde_json::to_value(&machine)?;

    trace::take();

    let mut restored: StateMachine<Washer> = serde_json::from_value(value)?;

    assert!(trace::take().is_empty());

    restored.init(&mut ());

    assert_eq!(trace::take(), ["enter loading", "enter opened"]);
    assert_eq!(restored.factory_calls, 1);

    Ok(())
}

#[test]
fn exited_machine_round_trips_as_terminated() -> Result<(), serde_json::Error> {
    let value = json!({
        "shared_storage": { "factory_calls": 0, "door": null },
        "state": { "Washing": {} },
        "termination": { "Exited": "Done" },
    });

    let mut restored: StateMachine<Washer> = serde_json::from_value(value.clone())?;

    restored.init(&mut ());

    assert!(restored.is_terminated());
    assert_eq!(
        restored.termination(),
        Some(&Termination::Exited(Ending::Done))
    );
    assert!(trace::take().is_empty());
    assert_eq!(serde_json::to_value(&restored)?, value);

    Ok(())
}

#[test]
fn terminated_machine_round_trips_as_terminated() -> Result<(), serde_json::Error> {
    let value = json!({
        "shared_storage": { "factory_calls": 0, "door": null },
        "state": { "Washing": {} },
        "termination": "Terminated",
    });

    let mut restored: StateMachine<Washer> = serde_json::from_value(value.clone())?;

    restored.init(&mut ());

    assert!(restored.is_terminated());
    assert_eq!(restored.termination(), Some(&Termination::Terminated));
    assert!(trace::take().is_empty());
    assert_eq!(serde_json::to_value(&restored)?, value);

    restored.restart(&mut ());

    assert_eq!(restored.termination(), None);
    assert_eq!(restored.state(), &State::Idle {});
    assert!(trace::take().is_empty());

    Ok(())
}

#[proptest]
fn round_trip_preserves_state_for_any_leaf(leaf: Leaf) -> Result<(), TestCaseError> {
    let machine = machine_at(leaf);
    let serialized = serde_json::to_string(&machine)?;
    let restored: StateMachine<Washer> = serde_json::from_str(&serialized)?;

    proptest::prop_assert_eq!(restored.state(), machine.state());
    proptest::prop_assert_eq!(restored.termination(), machine.termination());
    proptest::prop_assert_eq!(restored.factory_calls, machine.factory_calls);
    proptest::prop_assert_eq!(restored.door.is_some(), machine.door.is_some());

    Ok(())
}

#[test]
fn initializing_deserialized_machine_runs_no_initial_effect() -> Result<(), serde_json::Error> {
    let machine = hand_written::Lamp.uninitialized_state_machine();
    let serialized = serde_json::to_string(&machine)?;
    let restored: sotu::blocking::UninitializedStateMachine<hand_written::Lamp> =
        serde_json::from_str(&serialized)?;

    restored.init(&mut ());

    assert_eq!(trace::take(), ["enter start"]);

    Ok(())
}

#[test]
fn initializing_deserialized_nested_leaf_runs_no_initial_effect() -> Result<(), serde_json::Error> {
    let value = json!({
        "shared_storage": null,
        "state": "Leaf",
        "termination": null,
    });
    let restored: sotu::blocking::UninitializedStateMachine<hand_written::Lamp> =
        serde_json::from_value(value)?;

    restored.init(&mut ());

    assert_eq!(trace::take(), ["enter outer", "enter middle", "enter leaf"]);

    Ok(())
}

#[test]
fn restarting_deserialized_machine_runs_the_machine_initial_effect() -> Result<(), serde_json::Error>
{
    let value = json!({
        "shared_storage": null,
        "state": "Leaf",
        "termination": "Terminated",
    });
    let restored: sotu::blocking::UninitializedStateMachine<hand_written::Lamp> =
        serde_json::from_value(value)?;
    let mut initialized = restored.init(&mut ());

    assert!(trace::take().is_empty());

    initialized.restart(&mut ());

    assert_eq!(trace::take(), ["machine initial effect", "enter start"]);

    Ok(())
}

#[test]
fn initializing_deserialized_machine_runs_no_completion() -> Result<(), serde_json::Error> {
    let mut machine = kiln::Kiln.state_machine();

    machine.init(&mut ());

    assert_eq!(trace::take(), ["complete"]);

    let serialized = serde_json::to_string(&machine)?;
    let mut restored: StateMachine<kiln::Kiln> = serde_json::from_str(&serialized)?;

    restored.init(&mut ());

    assert!(trace::take().is_empty());
    assert_eq!(restored.state(), &kiln::State::Cold {});

    Ok(())
}
