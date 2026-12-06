#![cfg(feature = "async")]

mod common;

use common::pending_once::pending_once;
use common::trace;
use futures::executor::block_on;
use sotu::prelude::*;

// The effect handlers of the mounted machines are `async`, so that every entry
// effect suspends once while it runs.

// MARK: Door

mod door {
    use sotu::prelude::*;

    use super::{pending_once, trace};

    pub struct Door;

    impl Default for Door {
        fn default() -> Self {
            trace::record("door created");

            Door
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

    #[state_machine(initial = State::opened(), entry_point = DoorEntry, effect = DoorEffect)]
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

        #[state(entry_action = enter_ajar)]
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

        #[effect_handler]
        async fn apply(effect: &DoorEffect) {
            trace::record(match effect {
                DoorEffect::Creak => "door entry effect ajar",
            });
            pending_once().await;
        }
    }
}

// MARK: Corridor

mod corridor {
    use sotu::prelude::*;

    use super::{door, trace};

    /// A parent whose superstate has an initial function that targets an entry
    /// point of the mounted door.
    #[derive(Default)]
    pub struct Corridor {
        pub door: Option<door::Door>,
    }

    pub enum Event {
        Enter,
    }

    pub enum Effect {
        Moved,
        Settled,
    }

    #[state_machine(
        initial = State::outside(),
        awaitable,
        effect = Effect,
        before_transition = Self::before_transition
    )]
    impl Corridor {
        async fn before_transition(&mut self, _source: &State, _target: &State) {
            trace::record("before transition");
        }

        #[state]
        fn outside(event: &Event) -> Outcome<Self> {
            match event {
                Event::Enter => Transition(Superstate::hall().into(), Effect::Moved),
            }
        }

        #[initial]
        fn hall_initial() -> (StateTarget<Self>, Effect) {
            (
                Superstate::doorway_via(door::DoorEntry::Ajar),
                Effect::Settled,
            )
        }

        #[superstate(initial = hall_initial, entry_action = enter_hall)]
        fn hall() -> Outcome<Self> {
            Super
        }

        #[submachine(
            machine = door::Door,
            field = door,
            superstate = hall,
            entry_action = enter_doorway
        )]
        fn doorway() -> Outcome<Self> {
            Super
        }

        #[action]
        fn enter_hall() {
            trace::record("enter hall");
        }

        #[action]
        fn enter_doorway() {
            trace::record("enter doorway");
        }

        #[effect_handler]
        async fn apply(effect: &Effect) {
            trace::record(match effect {
                Effect::Moved => "effect moved",
                Effect::Settled => "hall initial effect",
            });
        }
    }
}

// MARK: Porch

mod porch {
    use sotu::prelude::*;

    use super::{door, trace};

    /// A parent whose superstate has an initial expression that targets an
    /// entry point of the mounted door.
    #[derive(Default)]
    pub struct Porch {
        pub door: Option<door::Door>,
    }

    pub enum Event {
        Enter,
    }

    #[state_machine(initial = State::outside(), awaitable)]
    impl Porch {
        #[state]
        fn outside(event: &Event) -> Outcome<Self> {
            match event {
                Event::Enter => Transition(Superstate::landing().into(), ()),
            }
        }

        #[superstate(
            initial = Superstate::doorway_via(door::DoorEntry::Ajar),
            entry_action = enter_landing
        )]
        fn landing() -> Outcome<Self> {
            Super
        }

        #[submachine(
            machine = door::Door,
            field = door,
            superstate = landing,
            entry_action = enter_doorway
        )]
        fn doorway() -> Outcome<Self> {
            Super
        }

        #[action]
        fn enter_landing() {
            trace::record("enter landing");
        }

        #[action]
        fn enter_doorway() {
            trace::record("enter doorway");
        }
    }
}

// MARK: Latch

mod latch {
    use sotu::prelude::*;

    use super::{pending_once, trace};

    #[derive(Event)]
    pub enum Event {}

    pub struct Latch {
        pub clicks: u32,
    }

    impl Default for Latch {
        fn default() -> Self {
            trace::record("latch created");

            Self { clicks: 0 }
        }
    }

    pub enum LatchEffect {
        Click,
    }

    pub enum LatchEntry {
        Open,
    }

    #[state_machine(initial = State::free(), entry_point = LatchEntry, effect = LatchEffect)]
    impl Latch {
        #[entry_point_handler]
        fn enter(entry_point: LatchEntry) -> (StateTarget<Self>, LatchEffect) {
            match entry_point {
                LatchEntry::Open => (State::free().into(), LatchEffect::Click),
            }
        }

        #[state(entry_action = enter_free)]
        fn free(event: &Event) -> Outcome<Self> {
            match *event {}
        }

        #[action]
        fn enter_free() {
            trace::record("latch enter free");
        }

        #[effect_handler]
        async fn apply(&mut self, effect: &LatchEffect) {
            match effect {
                LatchEffect::Click => {
                    self.clicks += 1;
                    trace::record("latch entry effect");
                }
            }
            pending_once().await;
        }
    }
}

// MARK: Gate

mod gate {
    use sotu::prelude::*;

    use super::{latch, trace};

    /// A child whose machine-level initial transition enters its latch at an
    /// entry point.
    pub struct Gate {
        pub bolt: Option<latch::Latch>,
    }

    impl Default for Gate {
        fn default() -> Self {
            trace::record("gate created");

            Self { bolt: None }
        }
    }

    pub struct Nudge;

    #[derive(Event)]
    pub enum Event {
        Nudge(Nudge),
    }

    #[state_machine(initial = Superstate::bolt_via(latch::LatchEntry::Open), awaitable)]
    impl Gate {
        #[submachine(machine = latch::Latch, field = bolt, entry_action = enter_bolt)]
        fn bolt(event: &Event) -> Outcome<Self> {
            match event {
                Event::Nudge(_) => Super,
            }
        }

        #[action]
        fn enter_bolt() {
            trace::record("bolt enter");
        }
    }
}

// MARK: Court

mod court {
    use sotu::prelude::*;

    use super::{gate, trace};

    #[derive(Default)]
    pub struct Court {
        pub gate: Option<gate::Gate>,
    }

    pub struct Enter;

    #[derive(Event)]
    pub enum Event {
        Enter(Enter),
        Nudge(gate::Nudge),
    }

    #[state_machine(initial = State::street(), awaitable, before_transition = Self::before_transition)]
    impl Court {
        async fn before_transition(&mut self, _source: &State, _target: &State) {
            trace::record("before transition");
        }

        #[state]
        fn street(event: &Event) -> Outcome<Self> {
            match event {
                Event::Enter(_) => Transition(Superstate::entrance().into(), ()),
                Event::Nudge(_) => Handled,
            }
        }

        #[submachine(machine = gate::Gate, field = gate, entry_action = enter_entrance)]
        fn entrance(event: &Event) -> Outcome<Self> {
            match event {
                Event::Nudge(_) => Super,
                _ => Handled,
            }
        }

        #[action]
        fn enter_entrance() {
            trace::record("entrance enter");
        }
    }
}

// MARK: Tests

#[test]
fn superstate_initial_into_entry_point_runs_the_entry_effect() {
    let mut machine = corridor::Corridor::default().state_machine();

    block_on(async {
        machine.init(&mut ()).await;
        trace::take();

        machine.handle(corridor::Event::Enter, &mut ()).await;
    });

    assert_eq!(
        trace::take(),
        [
            "before transition",
            "effect moved",
            "enter hall",
            "hall initial effect",
            "door created",
            "enter doorway",
            "door entry effect ajar",
            "door enter ajar"
        ]
    );
    assert!(matches!(
        machine.state(),
        corridor::State::Doorway(door::State::Ajar {})
    ));
}

#[test]
fn superstate_initial_expression_into_entry_point_runs_the_entry_effect() {
    let mut machine = porch::Porch::default().state_machine();

    block_on(async {
        machine.init(&mut ()).await;
        trace::take();

        machine.handle(porch::Event::Enter, &mut ()).await;
    });

    assert_eq!(
        trace::take(),
        [
            "enter landing",
            "door created",
            "enter doorway",
            "door entry effect ajar",
            "door enter ajar"
        ]
    );
}

#[test]
fn default_mount_entry_runs_the_child_initial_entry_point_effect() {
    let mut machine = court::Court::default().state_machine();

    block_on(async {
        machine.init(&mut ()).await;
        trace::take();

        machine.handle(court::Enter, &mut ()).await;
    });

    assert_eq!(
        trace::take(),
        [
            "before transition",
            "gate created",
            "entrance enter",
            "latch created",
            "bolt enter",
            "latch entry effect",
            "latch enter free"
        ]
    );
    let latch = machine.gate.as_ref().unwrap().bolt.as_ref().unwrap();
    assert_eq!(latch.clicks, 1);
}
