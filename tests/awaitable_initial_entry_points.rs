#![cfg(feature = "async")]

mod common;

use common::interrupt::poll_then_drop;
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
        Ignore,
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
                Event::Ignore => Handled,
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

// MARK: Blocking Door

mod blocking_door {
    use sotu::prelude::*;

    use super::trace;

    /// The blocking counterpart of the door.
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
        fn apply(effect: &DoorEffect) {
            trace::record(match effect {
                DoorEffect::Creak => "door entry effect ajar",
            });
        }
    }
}

// MARK: Foyer

mod foyer {
    use sotu::prelude::*;

    use super::{blocking_door, trace};

    /// An awaitable parent whose superstate has an initial function that
    /// targets an entry point of a blocking child.
    #[derive(Default)]
    pub struct Foyer {
        pub door: Option<blocking_door::Door>,
    }

    pub enum Event {
        Enter,
    }

    pub enum Effect {
        Moved,
        Settled,
    }

    #[state_machine(initial = State::outside(), awaitable, effect = Effect)]
    impl Foyer {
        #[state]
        fn outside(event: &Event) -> Outcome<Self> {
            match event {
                Event::Enter => Transition(Superstate::hall().into(), Effect::Moved),
            }
        }

        #[initial]
        fn hall_initial() -> (StateTarget<Self>, Effect) {
            (
                Superstate::doorway_via(blocking_door::DoorEntry::Ajar),
                Effect::Settled,
            )
        }

        #[superstate(initial = hall_initial, entry_action = enter_hall)]
        fn hall() -> Outcome<Self> {
            Super
        }

        #[submachine(
            machine = blocking_door::Door,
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

// MARK: Cargo

mod cargo {
    use sotu::prelude::*;

    use super::{pending_once, trace};

    pub struct Cargo;

    impl Default for Cargo {
        fn default() -> Self {
            trace::record("cargo created");

            Cargo
        }
    }

    #[derive(Event)]
    pub enum Event {}

    pub enum CargoEffect {
        Pop,
    }

    pub enum CargoEntry {
        Open,
    }

    #[state_machine(initial = State::closed(), entry_point = CargoEntry, effect = CargoEffect)]
    impl Cargo {
        #[entry_point_handler]
        fn enter(entry_point: CargoEntry) -> (StateTarget<Self>, CargoEffect) {
            match entry_point {
                CargoEntry::Open => (State::open().into(), CargoEffect::Pop),
            }
        }

        #[state(entry_action = enter_closed)]
        fn closed(event: &Event) -> Outcome<Self> {
            match *event {}
        }

        #[state(entry_action = enter_open)]
        fn open(event: &Event) -> Outcome<Self> {
            match *event {}
        }

        #[action]
        fn enter_closed() {
            trace::record("cargo enter closed");
        }

        #[action]
        fn enter_open() {
            trace::record("cargo enter open");
        }

        #[effect_handler]
        async fn apply(effect: &CargoEffect) {
            trace::record(match effect {
                CargoEffect::Pop => "cargo entry effect",
            });
            pending_once().await;
        }
    }
}

// MARK: Depot

mod depot {
    use sotu::prelude::*;

    use super::{cargo, pending_once, trace};

    /// A child whose entry point targets a superstate, which in turn has an
    /// initial transition into an entry point of its own mount.
    pub struct Depot {
        pub cargo: Option<cargo::Cargo>,
    }

    impl Default for Depot {
        fn default() -> Self {
            trace::record("depot created");

            Self { cargo: None }
        }
    }

    pub struct Nudge;

    #[derive(Event)]
    pub enum Event {
        Nudge(Nudge),
    }

    pub enum DepotEffect {
        Reach,
    }

    pub enum DepotEntry {
        Shelf,
    }

    #[state_machine(initial = State::floor(), entry_point = DepotEntry, effect = DepotEffect)]
    impl Depot {
        #[entry_point_handler]
        fn enter(entry_point: DepotEntry) -> (StateTarget<Self>, DepotEffect) {
            match entry_point {
                DepotEntry::Shelf => (Superstate::shelf(), DepotEffect::Reach),
            }
        }

        #[state(entry_action = enter_floor)]
        fn floor(event: &Event) -> Outcome<Self> {
            match event {
                Event::Nudge(_) => Handled,
            }
        }

        #[superstate(
            initial = Superstate::cargo_via(cargo::CargoEntry::Open),
            entry_action = enter_shelf
        )]
        fn shelf(event: &Event) -> Outcome<Self> {
            match event {
                Event::Nudge(_) => Super,
            }
        }

        #[submachine(
            machine = cargo::Cargo,
            field = cargo,
            superstate = shelf,
            entry_action = enter_cargo
        )]
        fn cargo(event: &Event) -> Outcome<Self> {
            match event {
                Event::Nudge(_) => Super,
            }
        }

        #[action]
        fn enter_floor() {
            trace::record("depot enter floor");
        }

        #[action]
        fn enter_shelf() {
            trace::record("depot enter shelf");
        }

        #[action]
        fn enter_cargo() {
            trace::record("enter cargo");
        }

        #[effect_handler]
        async fn apply(effect: &DepotEffect) {
            trace::record(match effect {
                DepotEffect::Reach => "depot entry effect",
            });
            pending_once().await;
        }
    }
}

// MARK: Warehouse

mod warehouse {
    use sotu::prelude::*;

    use super::{depot, trace};

    #[derive(Default)]
    pub struct Warehouse {
        pub depot: Option<depot::Depot>,
    }

    pub struct Load;

    #[derive(Event)]
    pub enum Event {
        Load(Load),
        Nudge(depot::Nudge),
    }

    pub enum Effect {
        Moved,
    }

    #[state_machine(
        initial = State::dock(),
        awaitable,
        effect = Effect,
        before_transition = Self::before_transition
    )]
    impl Warehouse {
        async fn before_transition(&mut self, _source: &State, _target: &State) {
            trace::record("before transition");
        }

        #[state]
        fn dock(event: &Event) -> Outcome<Self> {
            match event {
                Event::Nudge(_) => Handled,
                Event::Load(_) => Transition(
                    Superstate::annex_via(depot::DepotEntry::Shelf).into(),
                    Effect::Moved,
                ),
            }
        }

        #[submachine(machine = depot::Depot, field = depot, entry_action = enter_annex)]
        fn annex(event: &Event) -> Outcome<Self> {
            match event {
                Event::Nudge(_) => Super,
                Event::Load(_) => Handled,
            }
        }

        #[action]
        fn enter_annex() {
            trace::record("enter annex");
        }

        #[effect_handler]
        async fn apply(effect: &Effect) {
            trace::record(match effect {
                Effect::Moved => "effect moved",
            });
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

#[test]
fn initial_entry_point_target_composes_with_an_outer_transition() {
    let mut machine = warehouse::Warehouse::default().state_machine();

    block_on(async {
        machine.init(&mut ()).await;
        trace::take();

        machine.handle(warehouse::Load, &mut ()).await;
    });

    assert_eq!(
        trace::take(),
        [
            "before transition",
            "effect moved",
            "depot created",
            "enter annex",
            "depot entry effect",
            "depot enter shelf",
            "cargo created",
            "enter cargo",
            "cargo entry effect",
            "cargo enter open"
        ]
    );
}

#[test]
fn dropped_initial_entry_effect_resumes_without_repeating_entries() {
    let mut machine = corridor::Corridor::default().state_machine();
    block_on(machine.init(&mut ()));
    trace::take();

    assert!(!poll_then_drop(
        machine.handle(corridor::Event::Enter, &mut ()),
        1
    ));
    block_on(machine.handle(corridor::Event::Ignore, &mut ()));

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
fn dropped_nested_initial_entry_effect_resumes_without_repeating_entries() {
    let mut machine = warehouse::Warehouse::default().state_machine();
    block_on(machine.init(&mut ()));
    trace::take();

    assert!(!poll_then_drop(machine.handle(warehouse::Load, &mut ()), 2));
    block_on(machine.handle(warehouse::Load, &mut ()));

    assert_eq!(
        trace::take(),
        [
            "before transition",
            "effect moved",
            "depot created",
            "enter annex",
            "depot entry effect",
            "depot enter shelf",
            "cargo created",
            "enter cargo",
            "cargo entry effect",
            "cargo entry effect",
            "cargo enter open"
        ]
    );
}

#[test]
fn blocking_child_initial_entry_point_runs_under_an_awaitable_parent() {
    let mut machine = foyer::Foyer::default().state_machine();

    block_on(async {
        machine.init(&mut ()).await;
        trace::take();

        machine.handle(foyer::Event::Enter, &mut ()).await;
    });

    assert_eq!(
        trace::take(),
        [
            "effect moved",
            "enter hall",
            "hall initial effect",
            "door created",
            "enter doorway",
            "door entry effect ajar",
            "door enter ajar"
        ]
    );
}
