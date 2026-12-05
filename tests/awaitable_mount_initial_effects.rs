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
