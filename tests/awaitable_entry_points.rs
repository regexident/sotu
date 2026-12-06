#![cfg(feature = "async")]

mod common;

use common::pending_once::pending_once;
use common::trace;
use futures::executor::block_on;
use sotu::prelude::*;

// The effect handlers of the mounted machines are `async`, so that every entry
// effect and initial effect of an entry suspends once while it runs.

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

// MARK: Hall

mod hall {
    use sotu::prelude::*;

    use super::{door, trace};

    #[derive(Default)]
    pub struct Hall {
        pub door: Option<door::Door>,
    }

    pub enum Event {
        Via,
        Direct,
    }

    pub enum Effect {
        Moved,
    }

    #[state_machine(initial = State::outside(), awaitable, effect = Effect)]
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
                Event::Via => Transition(
                    Superstate::doorway_via(door::DoorEntry::Ajar).into(),
                    Effect::Moved,
                ),
                Event::Direct => {
                    Transition(State::doorway(door::State::ajar()).into(), Effect::Moved)
                }
            }
        }

        #[submachine(machine = door::Door, field = door, entry_action = enter_doorway)]
        fn doorway() -> Outcome<Self> {
            Super
        }

        #[action]
        fn exit_outside() {
            trace::record("exit outside");
        }

        #[action]
        fn enter_doorway() {
            trace::record("doorway enter");
        }
    }
}

// MARK: Vault

mod vault {
    use sotu::prelude::*;

    use super::{pending_once, trace};

    /// A child whose entry points target a superstate with an initial effect,
    /// or a leaf inside it.
    #[derive(Default)]
    pub struct Vault;

    #[derive(Event)]
    pub enum Event {}

    pub enum VaultEffect {
        Reach,
        Unpack,
    }

    pub enum VaultEntry {
        Upper,
        Shelf,
    }

    #[state_machine(
        initial = State::lower(),
        entry_point = VaultEntry,
        effect = VaultEffect
    )]
    impl Vault {
        #[entry_point_handler]
        fn enter(entry_point: VaultEntry) -> (StateTarget<Self>, VaultEffect) {
            match entry_point {
                VaultEntry::Upper => (State::upper().into(), VaultEffect::Reach),
                VaultEntry::Shelf => (Superstate::shelf(), VaultEffect::Reach),
            }
        }

        #[initial]
        fn shelf_initial() -> (StateTarget<Self>, VaultEffect) {
            (State::lower().into(), VaultEffect::Unpack)
        }

        #[superstate(initial = shelf_initial, entry_action = enter_shelf)]
        fn shelf() -> Outcome<Self> {
            Super
        }

        #[state(superstate = shelf, entry_action = enter_lower)]
        fn lower(event: &Event) -> Outcome<Self> {
            match *event {}
        }

        #[state(superstate = shelf, entry_action = enter_upper)]
        fn upper(event: &Event) -> Outcome<Self> {
            match *event {}
        }

        #[action]
        fn enter_shelf() {
            trace::record("enter shelf");
        }

        #[action]
        fn enter_lower() {
            trace::record("enter lower");
        }

        #[action]
        fn enter_upper() {
            trace::record("enter upper");
        }

        #[effect_handler]
        async fn apply(effect: &VaultEffect) {
            trace::record(match effect {
                VaultEffect::Reach => "vault entry effect",
                VaultEffect::Unpack => "shelf initial effect",
            });
            pending_once().await;
        }
    }
}

// MARK: Bank

mod bank {
    use sotu::prelude::*;

    use super::vault;

    #[derive(Default)]
    pub struct Bank {
        pub vault: Option<vault::Vault>,
    }

    pub enum Event {
        ToLeaf,
        ToShelf,
    }

    #[state_machine(initial = State::lobby(), awaitable)]
    impl Bank {
        #[state]
        fn lobby(event: &Event) -> Outcome<Self> {
            match event {
                Event::ToLeaf => Transition(
                    Superstate::strongroom_via(vault::VaultEntry::Upper).into(),
                    (),
                ),
                Event::ToShelf => Transition(
                    Superstate::strongroom_via(vault::VaultEntry::Shelf).into(),
                    (),
                ),
            }
        }

        #[submachine(machine = vault::Vault, field = vault)]
        fn strongroom() -> Outcome<Self> {
            Super
        }
    }
}

// MARK: Tests

#[test]
fn entry_point_runs_entry_effect_after_mount_entry() {
    block_on(async {
        let mut machine = hall::Hall::default().state_machine();
        machine.init(&mut ()).await;
        trace::take();

        machine.handle(hall::Event::Via, &mut ()).await;

        assert!(matches!(
            machine.state(),
            hall::State::Doorway(door::State::Ajar {})
        ));
    });

    assert_eq!(
        trace::take(),
        [
            "exit outside",
            "effect moved",
            "door created",
            "doorway enter",
            "door entry effect ajar",
            "door enter ajar"
        ]
    );
}

#[test]
fn direct_entry_runs_no_child_initial_or_entry_effect() {
    block_on(async {
        let mut machine = hall::Hall::default().state_machine();
        machine.init(&mut ()).await;
        trace::take();

        machine.handle(hall::Event::Direct, &mut ()).await;
    });

    assert_eq!(
        trace::take(),
        [
            "exit outside",
            "effect moved",
            "door created",
            "doorway enter",
            "door enter ajar"
        ]
    );
}

#[test]
fn entry_point_into_a_nested_leaf_runs_no_enclosing_initial_effect() {
    block_on(async {
        let mut machine = bank::Bank::default().state_machine();
        machine.init(&mut ()).await;
        trace::take();

        machine.handle(bank::Event::ToLeaf, &mut ()).await;
    });

    assert_eq!(
        trace::take(),
        ["vault entry effect", "enter shelf", "enter upper"]
    );
}

#[test]
fn entry_point_into_a_composite_runs_its_initial_effect() {
    block_on(async {
        let mut machine = bank::Bank::default().state_machine();
        machine.init(&mut ()).await;
        trace::take();

        machine.handle(bank::Event::ToShelf, &mut ()).await;
    });

    assert_eq!(
        trace::take(),
        [
            "vault entry effect",
            "enter shelf",
            "shelf initial effect",
            "enter lower"
        ]
    );
}
