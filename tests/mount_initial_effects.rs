mod common;

use common::trace;
use sotu::prelude::*;

// MARK: Bulb

mod bulb {
    use sotu::prelude::*;

    use super::trace;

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
        fn apply(effect: &BulbEffect) {
            trace::record(match effect {
                BulbEffect::Boot => "bulb boot",
                BulbEffect::Lit => "bulb lit",
            });
        }
    }
}

// MARK: Lamp

mod lamp {
    use sotu::prelude::*;

    use super::{bulb, trace};

    /// A parent that mounts a bulb. With `unplugged`, the entry action of the
    /// mount empties the instance field.
    #[derive(Default)]
    pub struct Lamp {
        pub unplugged: bool,
        pub bulb: Option<bulb::Bulb>,
    }

    pub enum Event {
        On,
        Direct,
    }

    #[state_machine(initial = State::off(), before_transition = Self::before)]
    impl Lamp {
        fn before(&mut self, _source: &State, _target: &State) {
            trace::record("before transition");
        }

        #[state]
        fn off(event: &Event) -> Outcome<Self> {
            match event {
                Event::On => Transition(Superstate::socket().into(), ()),
                Event::Direct => Transition(State::socket(bulb::State::glow()).into(), ()),
            }
        }

        #[submachine(machine = bulb::Bulb, field = bulb, entry_action = enter_socket)]
        fn socket() -> Outcome<Self> {
            Super
        }

        #[action]
        fn enter_socket(&mut self) {
            trace::record("enter socket");

            if self.unplugged {
                self.bulb = None;
            }
        }
    }
}

// MARK: Tests

#[test]
fn default_mount_entry_runs_child_initial_effects() {
    let mut machine = lamp::Lamp::default()
        .uninitialized_state_machine()
        .init(&mut ());
    trace::take();

    machine.handle(lamp::Event::On, &mut ());

    assert_eq!(
        trace::take(),
        [
            "before transition",
            "bulb created",
            "enter socket",
            "bulb boot",
            "enter lit",
            "enter glow"
        ]
    );
}

#[test]
fn direct_mount_entry_runs_no_child_initial_effect() {
    let mut machine = lamp::Lamp::default()
        .uninitialized_state_machine()
        .init(&mut ());
    trace::take();

    machine.handle(lamp::Event::Direct, &mut ());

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
fn emptied_instance_field_skips_child_initial_effects() {
    let lamp = lamp::Lamp {
        unplugged: true,
        bulb: None,
    };
    let mut machine = lamp.uninitialized_state_machine().init(&mut ());
    trace::take();

    machine.handle(lamp::Event::On, &mut ());

    assert_eq!(
        trace::take(),
        ["before transition", "bulb created", "enter socket"]
    );
}
