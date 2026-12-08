#![cfg(feature = "async")]

mod common;

use common::interrupt::poll_then_drop;
use common::pending_once::pending_once;
use common::trace;
use futures::executor::block_on;
use sotu::prelude::*;

// Every effect handler of an awaitable fixture records before its only await,
// and every action and hook is synchronous. A future can therefore only be
// suspended inside an effect, and each poll stops in the next one.

// MARK: Bulb

mod bulb {
    use sotu::prelude::*;

    use super::{pending_once, trace};

    pub struct Bulb;

    impl Default for Bulb {
        fn default() -> Self {
            trace::record("bulb created");

            Bulb
        }
    }

    #[derive(Event)]
    pub enum Event {}

    pub enum BulbEffect {
        Boot,
        Lit,
    }

    #[state_machine(initial = start, effect = BulbEffect)]
    impl Bulb {
        #[initial]
        fn start() -> (StateTarget<Self>, BulbEffect) {
            (Superstate::lit(), BulbEffect::Boot)
        }

        #[initial]
        fn lit_initial() -> (StateTarget<Self>, BulbEffect) {
            (State::glow().into(), BulbEffect::Lit)
        }

        #[superstate(initial = lit_initial, entry_action = enter_lit)]
        fn lit() -> Outcome<Self> {
            Super
        }

        #[state(superstate = lit, entry_action = enter_glow)]
        fn glow(event: &Event) -> Outcome<Self> {
            match *event {}
        }

        #[action]
        fn enter_lit() {
            trace::record("enter lit");
        }

        #[action]
        fn enter_glow() {
            trace::record("enter glow");
        }

        #[effect_handler]
        async fn apply(effect: &BulbEffect) {
            trace::record(match effect {
                BulbEffect::Boot => "bulb boot",
                BulbEffect::Lit => "bulb lit",
            });
            pending_once().await;
        }
    }
}

// MARK: Lamp

mod lamp {
    use sotu::prelude::*;

    use super::{bulb, trace};

    #[derive(Default)]
    pub struct Lamp {
        pub bulb: Option<bulb::Bulb>,
    }

    pub enum Event {
        On,
        Direct,
        Ignore,
    }

    #[state_machine(initial = State::off(), awaitable, before_transition = Self::before)]
    impl Lamp {
        fn before(&mut self, _source: &State, _target: &State) {
            trace::record("before transition");
        }

        #[state]
        fn off(event: &Event) -> Outcome<Self> {
            match event {
                Event::On => Transition(Superstate::socket().into(), ()),
                Event::Direct => Transition(State::socket(bulb::State::glow()).into(), ()),
                Event::Ignore => Handled,
            }
        }

        #[submachine(machine = bulb::Bulb, field = bulb, entry_action = enter_socket)]
        fn socket() -> Outcome<Self> {
            Super
        }

        #[action]
        fn enter_socket() {
            trace::record("enter socket");
        }
    }
}

// MARK: Pendant

mod pendant {
    use sotu::prelude::*;

    use super::{bulb, pending_once, trace};

    /// A parent that mounts a bulb inside a superstate whose initial transition
    /// names the state of the bulb.
    #[derive(Default)]
    pub struct Pendant {
        pub bulb: Option<bulb::Bulb>,
    }

    pub enum Event {
        On,
    }

    pub enum PendantEffect {
        Switched,
        Powered,
    }

    #[state_machine(initial = State::off(), awaitable, effect = PendantEffect)]
    impl Pendant {
        #[state]
        fn off(event: &Event) -> Outcome<Self> {
            match event {
                Event::On => Transition(Superstate::powered().into(), PendantEffect::Switched),
            }
        }

        #[initial]
        fn powered_initial() -> (StateTarget<Self>, PendantEffect) {
            (
                State::socket(bulb::State::glow()).into(),
                PendantEffect::Powered,
            )
        }

        #[superstate(initial = powered_initial)]
        fn powered() -> Outcome<Self> {
            Super
        }

        #[submachine(machine = bulb::Bulb, field = bulb, superstate = powered)]
        fn socket() -> Outcome<Self> {
            Super
        }

        #[effect_handler]
        async fn apply(effect: &PendantEffect) {
            trace::record(match effect {
                PendantEffect::Switched => "switched effect",
                PendantEffect::Powered => "powered effect",
            });
            pending_once().await;
        }
    }
}

// MARK: Blocking Mounts

mod blocking_bulb {
    use sotu::prelude::*;

    use super::trace;

    /// The blocking counterpart of the bulb.
    #[derive(Default)]
    pub struct Bulb;

    #[derive(Event)]
    pub enum Event {}

    pub enum BulbEffect {
        Boot,
        Lit,
    }

    #[state_machine(initial = start, effect = BulbEffect)]
    impl Bulb {
        #[initial]
        fn start() -> (StateTarget<Self>, BulbEffect) {
            (Superstate::lit(), BulbEffect::Boot)
        }

        #[initial]
        fn lit_initial() -> (StateTarget<Self>, BulbEffect) {
            (State::glow().into(), BulbEffect::Lit)
        }

        #[superstate(initial = lit_initial)]
        fn lit() -> Outcome<Self> {
            Super
        }

        #[state(superstate = lit)]
        fn glow(event: &Event) -> Outcome<Self> {
            match *event {}
        }

        #[effect_handler]
        fn apply(effect: &BulbEffect) {
            trace::record(match effect {
                BulbEffect::Boot => "bulb boot",
                BulbEffect::Lit => "bulb lit",
            });
        }
    }
}

mod blocking_holder {
    use sotu::prelude::*;

    use super::{blocking_bulb, trace};

    /// A blocking child that mounts a bulb through its machine-level initial
    /// transition.
    #[derive(Default)]
    pub struct Holder {
        pub bulb: Option<blocking_bulb::Bulb>,
    }

    pub struct Press;

    #[derive(Event)]
    pub enum Event {
        Press(Press),
    }

    pub enum HolderEffect {
        Boot,
    }

    #[state_machine(initial = start, effect = HolderEffect)]
    impl Holder {
        #[initial]
        fn start() -> (StateTarget<Self>, HolderEffect) {
            (Superstate::socket(), HolderEffect::Boot)
        }

        #[submachine(machine = blocking_bulb::Bulb, field = bulb)]
        fn socket(event: &Event) -> Outcome<Self> {
            match event {
                Event::Press(_) => Super,
            }
        }

        #[effect_handler]
        fn apply(effect: &HolderEffect) {
            match effect {
                HolderEffect::Boot => trace::record("holder boot"),
            }
        }
    }
}

mod chandelier {
    use sotu::prelude::*;

    use super::blocking_holder;

    #[derive(Default)]
    pub struct Chandelier {
        pub arm: Option<blocking_holder::Holder>,
    }

    #[derive(Event)]
    pub enum Event {
        Press(blocking_holder::Press),
    }

    #[state_machine(initial = State::off(), awaitable)]
    impl Chandelier {
        #[state]
        fn off(event: &Event) -> Outcome<Self> {
            match event {
                Event::Press(_) => Transition(Superstate::arm().into(), ()),
            }
        }

        #[submachine(machine = blocking_holder::Holder, field = arm)]
        fn arm() -> Outcome<Self> {
            Super
        }
    }
}

// MARK: Tests

#[test]
fn default_mount_entry_runs_child_initial_effects() {
    block_on(async {
        let mut machine = lamp::Lamp::default()
            .uninitialized_state_machine()
            .init(&mut ())
            .await;
        trace::take();

        machine.handle(lamp::Event::On, &mut ()).await;
    });

    assert_eq!(
        trace::take(),
        [
            "before transition",
            "bulb created",
            "enter socket",
            "bulb boot",
            "enter lit",
            "bulb lit",
            "enter glow"
        ]
    );
}

#[test]
fn direct_mount_entry_runs_no_child_initial_effect() {
    block_on(async {
        let mut machine = lamp::Lamp::default()
            .uninitialized_state_machine()
            .init(&mut ())
            .await;
        trace::take();

        machine.handle(lamp::Event::Direct, &mut ()).await;
    });

    assert_eq!(
        trace::take(),
        [
            "before transition",
            "bulb created",
            "enter socket",
            "enter lit",
            "enter glow"
        ]
    );
}

#[test]
fn dropped_child_initial_effect_resumes_without_second_instance() {
    let mut machine = block_on(
        lamp::Lamp::default()
            .uninitialized_state_machine()
            .init(&mut ()),
    );
    trace::take();

    assert!(!poll_then_drop(machine.handle(lamp::Event::On, &mut ()), 1));
    block_on(machine.handle(lamp::Event::Ignore, &mut ()));

    assert_eq!(
        trace::take(),
        [
            "before transition",
            "bulb created",
            "enter socket",
            "bulb boot",
            "bulb boot",
            "enter lit",
            "bulb lit",
            "enter glow"
        ]
    );
}

#[test]
fn resume_completes_interrupted_child_initial_effect() {
    let mut machine = block_on(
        lamp::Lamp::default()
            .uninitialized_state_machine()
            .init(&mut ()),
    );
    trace::take();

    // The first poll suspends inside the initial effect of the mounted bulb.
    assert!(!poll_then_drop(machine.handle(lamp::Event::On, &mut ()), 1));
    assert!(machine.is_pending());
    assert!(machine.bulb.is_some());
    assert!(matches!(machine.state(), lamp::State::Socket(_)));

    assert_eq!(block_on(machine.resume(&mut ())), None);

    assert!(!machine.is_pending());
    assert!(matches!(
        machine.state(),
        lamp::State::Socket(bulb::State::Glow {})
    ));
    assert_eq!(
        trace::take(),
        [
            "before transition",
            "bulb created",
            "enter socket",
            "bulb boot",
            "bulb boot",
            "enter lit",
            "bulb lit",
            "enter glow"
        ]
    );
}

#[test]
fn superstate_initial_target_inside_mount_runs_child_initial_effects() {
    block_on(async {
        let mut machine = pendant::Pendant::default()
            .uninitialized_state_machine()
            .init(&mut ())
            .await;

        machine.handle(pendant::Event::On, &mut ()).await;
    });

    assert_eq!(
        trace::take(),
        [
            "switched effect",
            "powered effect",
            "bulb created",
            "bulb boot",
            "enter lit",
            "bulb lit",
            "enter glow"
        ]
    );
}

#[test]
fn nested_blocking_mounts_run_each_machine_initial_effect() {
    block_on(async {
        let mut machine = chandelier::Chandelier::default()
            .uninitialized_state_machine()
            .init(&mut ())
            .await;

        machine
            .handle(chandelier::Event::Press(blocking_holder::Press), &mut ())
            .await;
    });

    assert_eq!(trace::take(), ["holder boot", "bulb boot", "bulb lit"]);
}
