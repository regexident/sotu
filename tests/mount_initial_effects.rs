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

// MARK: Nested Mounts

mod holder {
    use sotu::prelude::*;

    use super::{bulb, trace};

    /// A child that mounts a bulb through its machine-level initial transition
    /// and maps its context to the one of the bulb.
    pub struct Holder {
        pub bulb: Option<bulb::Bulb>,
    }

    impl Default for Holder {
        fn default() -> Self {
            trace::record("holder created");

            Holder { bulb: None }
        }
    }

    pub struct Press;

    #[derive(Event)]
    pub enum Event {
        Press(Press),
    }

    pub enum HolderEffect {
        Boot,
    }

    #[state_machine(
        initial = start,
        context = &'ctx mut u32,
        effect = HolderEffect
    )]
    impl Holder {
        #[initial]
        fn start() -> (StateTarget<Self>, HolderEffect) {
            (Superstate::socket(), HolderEffect::Boot)
        }

        #[submachine(
            machine = bulb::Bulb,
            field = bulb,
            context = sotu::event::unit_context
        )]
        fn socket(event: &Event) -> Outcome<Self> {
            match event {
                Event::Press(_) => Super,
            }
        }

        #[effect_handler]
        fn apply(effect: &HolderEffect, context: &mut &mut u32) {
            match effect {
                HolderEffect::Boot => {
                    **context += 1;
                    trace::record("holder boot");
                }
            }
        }
    }
}

mod chandelier {
    use sotu::prelude::*;

    use super::holder;

    #[derive(Default)]
    pub struct Chandelier {
        pub arm: Option<holder::Holder>,
    }

    #[derive(Event)]
    pub enum Event {
        Press(holder::Press),
    }

    #[state_machine(initial = State::off(), context = &'ctx mut u32)]
    impl Chandelier {
        #[state]
        fn off(event: &Event) -> Outcome<Self> {
            match event {
                Event::Press(_) => Transition(Superstate::arm().into(), ()),
            }
        }

        #[submachine(machine = holder::Holder, field = arm)]
        fn arm() -> Outcome<Self> {
            Super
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
            "bulb lit",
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

#[test]
fn nested_mount_entry_runs_each_machine_initial_effect() {
    let mut boots = 0;
    let mut machine = chandelier::Chandelier::default()
        .uninitialized_state_machine()
        .init(&mut &mut boots);

    machine.handle(chandelier::Event::Press(holder::Press), &mut &mut boots);

    assert_eq!(
        trace::take(),
        [
            "holder created",
            "holder boot",
            "bulb created",
            "bulb boot",
            "enter lit",
            "bulb lit",
            "enter glow"
        ]
    );
    assert_eq!(boots, 1);
}
