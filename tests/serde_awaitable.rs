#![cfg(all(feature = "serde", feature = "async"))]

mod common;

use common::interrupt::poll_then_drop;
use common::trace;
use futures::executor::block_on;
use lamp::{Brighten, Ended, Lamp, State};
use serde_json::json;
use sotu::Termination;
use sotu::awaitable::{
    InitializedStateMachine, IntoStateMachineExt, StateMachine, UninitializedStateMachine,
};

// Every action of the fixture suspends once before it records itself, so a
// future that is polled a fixed number of times is dropped at a known await
// point of a transition.

mod lamp {
    use serde::{Deserialize, Serialize};
    use sotu::prelude::*;

    use super::common::pending_once::pending_once;
    use super::common::trace;

    pub struct Brighten;

    #[derive(Event)]
    pub enum Event {
        Brighten(Brighten),
    }

    #[derive(Eq, PartialEq, Debug, Serialize, Deserialize)]
    pub enum Ended {
        Done,
    }

    #[derive(Default, Serialize, Deserialize)]
    pub struct Lamp {
        pub watts: u32,
    }

    #[state_machine(
        initial = State::dim(),
        exit_point = Ended,
        state(derive(Eq, PartialEq, Debug, Serialize, Deserialize)),
        awaitable
    )]
    impl Lamp {
        #[state(superstate = powered, entry_action = enter_dim, exit_action = exit_dim)]
        fn dim(event: &Event) -> Outcome<Self> {
            match event {
                Event::Brighten(_) => Transition(State::bright().into(), ()),
            }
        }

        #[state(superstate = powered, entry_action = enter_bright)]
        fn bright(event: &Event) -> Outcome<Self> {
            match event {
                Event::Brighten(_) => Handled,
            }
        }

        #[superstate(entry_action = enter_powered)]
        fn powered(event: &Event) -> Outcome<Self> {
            match event {
                Event::Brighten(_) => Handled,
            }
        }

        #[action]
        async fn enter_dim() {
            pending_once().await;
            trace::record("enter dim");
        }

        #[action]
        async fn exit_dim() {
            pending_once().await;
            trace::record("exit dim");
        }

        #[action]
        async fn enter_bright() {
            pending_once().await;
            trace::record("enter bright");
        }

        #[action]
        async fn enter_powered() {
            pending_once().await;
            trace::record("enter powered");
        }
    }
}

/// A hand-written machine with the top-level leaf `Start` and the leaf `Leaf`
/// inside the superstate `Middle`, which lies inside the superstate `Outer`.
/// Every initial transition has a traced effect.
mod hand_written {
    use serde::{Deserialize, Serialize};
    use sotu::awaitable::{IntoStateMachine, State, Superstate};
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

        async fn call_effect<'ctx, 'data: 'ctx>(&mut self, effect: &Boot, _context: &mut ()) {
            trace::record(match effect {
                Boot::Machine => "machine initial effect",
                Boot::Outer => "outer initial effect",
                Boot::Middle => "middle initial effect",
            });
        }
    }

    impl State<Lamp> for LampState {
        async fn call_handler<'ctx, 'data: 'ctx>(
            &mut self,
            _shared_storage: &mut Lamp,
            _event: &(),
            _context: &mut (),
        ) -> Outcome<Lamp> {
            Outcome::Handled
        }

        async fn call_entry_action<'ctx, 'data: 'ctx>(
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
        async fn call_handler<'ctx, 'data: 'ctx>(
            &mut self,
            _shared_storage: &mut Lamp,
            _event: &(),
            _context: &mut (),
        ) -> Outcome<Lamp> {
            Outcome::Super
        }

        async fn call_entry_action<'ctx, 'data: 'ctx>(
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

        fn superstate(self) -> Option<LampSuperstate> {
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

/// A machine whose initial leaf records its completion in an `async`
/// completion function.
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
        async fn cooled() -> Outcome<Self> {
            trace::record("complete");

            Handled
        }
    }
}

fn initialized_lamp() -> InitializedStateMachine<Lamp> {
    let machine = block_on(Lamp::default().uninitialized_state_machine().init(&mut ()));

    trace::take();

    machine
}

/// Return a lamp whose `Brighten` transition was dropped after `polls` polls.
fn interrupted_lamp(polls: usize) -> InitializedStateMachine<Lamp> {
    let mut machine = initialized_lamp();

    assert!(!poll_then_drop(machine.handle(Brighten, &mut ()), polls));

    machine
}

#[test]
fn pending_progress_is_not_serialized() -> Result<(), serde_json::Error> {
    let machine = interrupted_lamp(1);
    let value = serde_json::to_value(&machine)?;
    let mut keys: Vec<&str> = value
        .as_object()
        .expect("a machine serializes as an object")
        .keys()
        .map(String::as_str)
        .collect();

    keys.sort_unstable();

    assert_eq!(keys, ["shared_storage", "state", "termination"]);

    // The first poll stops inside the exit action of `dim`, so the machine still
    // holds `dim`. The second poll completes that exit action, swaps the state
    // and stops inside the entry action of `bright`.
    for (polls, held, serialized, entered) in [
        (
            1,
            State::Dim {},
            json!({ "Dim": {} }),
            ["enter powered", "enter dim"],
        ),
        (
            2,
            State::Bright {},
            json!({ "Bright": {} }),
            ["enter powered", "enter bright"],
        ),
    ] {
        let machine = interrupted_lamp(polls);

        assert_eq!(machine.state(), &held);

        let value = serde_json::to_value(&machine)?;

        assert_eq!(
            value,
            json!({
                "shared_storage": { "watts": 0 },
                "state": serialized,
                "termination": null,
            })
        );

        trace::take();

        let restored: UninitializedStateMachine<Lamp> = serde_json::from_value(value)?;

        block_on(restored.init(&mut ()));

        assert_eq!(trace::take(), entered);
    }

    Ok(())
}

#[test]
fn awaitable_round_trip_initializes_deserialized_state() -> Result<(), serde_json::Error> {
    let mut machine = initialized_lamp();

    machine.inner_mut().watts = 40;

    block_on(machine.handle(Brighten, &mut ()));

    assert_eq!(machine.state(), &State::Bright {});

    trace::take();

    let serialized = serde_json::to_string(&machine)?;

    assert_eq!(
        serialized,
        r#"{"shared_storage":{"watts":40},"state":{"Bright":{}},"termination":null}"#
    );

    let uninitialized: UninitializedStateMachine<Lamp> = serde_json::from_str(&serialized)?;
    let mut lazy: StateMachine<Lamp> = serde_json::from_str(&serialized)?;

    assert!(trace::take().is_empty());
    assert_eq!(uninitialized.state(), &State::Bright {});
    assert_eq!(uninitialized.watts, 40);

    let initialized = block_on(uninitialized.init(&mut ()));

    assert_eq!(trace::take(), ["enter powered", "enter bright"]);
    assert_eq!(initialized.state(), &State::Bright {});
    assert_eq!(initialized.termination(), None);

    block_on(lazy.init(&mut ()));

    assert_eq!(trace::take(), ["enter powered", "enter bright"]);
    assert_eq!(lazy.state(), &State::Bright {});
    assert_eq!(lazy.watts, 40);

    Ok(())
}

#[test]
fn terminated_awaitable_machine_round_trips_for_each_kind() -> Result<(), serde_json::Error> {
    for (record, expected) in [
        (
            json!({ "Exited": "Done" }),
            Termination::Exited(Ended::Done),
        ),
        (json!("Terminated"), Termination::Terminated),
    ] {
        let value = json!({
            "shared_storage": { "watts": 0 },
            "state": { "Dim": {} },
            "termination": record,
        });

        let restored: UninitializedStateMachine<Lamp> = serde_json::from_value(value.clone())?;
        let initialized = block_on(restored.init(&mut ()));

        assert!(initialized.is_terminated());
        assert_eq!(initialized.termination(), Some(&expected));
        assert!(trace::take().is_empty());
        assert_eq!(serde_json::to_value(&initialized)?, value);
    }

    Ok(())
}

#[test]
fn initializing_deserialized_machine_runs_no_initial_effect() -> Result<(), serde_json::Error> {
    let machine = IntoStateMachineExt::uninitialized_state_machine(hand_written::Lamp);
    let serialized = serde_json::to_string(&machine)?;
    let restored: UninitializedStateMachine<hand_written::Lamp> =
        serde_json::from_str(&serialized)?;

    block_on(restored.init(&mut ()));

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
    let restored: UninitializedStateMachine<hand_written::Lamp> = serde_json::from_value(value)?;

    block_on(restored.init(&mut ()));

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
    let restored: UninitializedStateMachine<hand_written::Lamp> = serde_json::from_value(value)?;
    let mut initialized = block_on(restored.init(&mut ()));

    assert!(trace::take().is_empty());

    block_on(initialized.restart(&mut ()));

    assert_eq!(trace::take(), ["machine initial effect", "enter start"]);

    Ok(())
}

#[test]
fn initializing_deserialized_machine_runs_no_completion() -> Result<(), serde_json::Error> {
    let mut machine = kiln::Kiln.state_machine();

    block_on(machine.init(&mut ()));

    assert_eq!(trace::take(), ["complete"]);

    let serialized = serde_json::to_string(&machine)?;
    let mut restored: StateMachine<kiln::Kiln> = serde_json::from_str(&serialized)?;

    block_on(restored.init(&mut ()));

    assert!(trace::take().is_empty());
    assert_eq!(restored.state(), &kiln::State::Cold {});

    Ok(())
}
