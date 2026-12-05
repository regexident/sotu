mod common;

use common::trace;
use sotu::prelude::*;

// MARK: Machine Initial Function

mod lamp {
    use sotu::prelude::*;

    use super::trace;

    pub struct Lamp;

    pub enum Effect {
        Boot(&'static str),
        Powered,
    }

    #[state_machine(initial = start, effect = Effect)]
    impl Lamp {
        #[initial]
        fn start() -> (StateTarget<Self>, Effect) {
            (Superstate::powered(), Effect::Boot("lamp"))
        }

        #[initial]
        fn powered_initial() -> (StateTarget<Self>, Effect) {
            (State::on().into(), Effect::Powered)
        }

        #[superstate(initial = powered_initial, entry_action = enter_powered)]
        fn powered() -> Outcome<Self> {
            Super
        }

        #[state(superstate = powered, entry_action = enter_on)]
        fn on() -> Outcome<Self> {
            Handled
        }

        #[action]
        fn enter_powered() {
            trace::record("enter powered");
        }

        #[action]
        fn enter_on() {
            trace::record("enter on");
        }

        #[effect_handler]
        fn apply(effect: &Effect) {
            trace::record(match effect {
                Effect::Boot("lamp") => "boot lamp",
                Effect::Boot(_) => "boot another device",
                Effect::Powered => "powered initial effect",
            });
        }
    }
}

#[test]
fn machine_initial_function_runs_its_effect_before_entering() {
    lamp::Lamp.uninitialized_state_machine().init(&mut ());

    assert_eq!(
        trace::take(),
        [
            "boot lamp",
            "enter powered",
            "powered initial effect",
            "enter on"
        ]
    );
}

// MARK: Nested Initial Functions

mod nested {
    use sotu::prelude::*;

    use super::trace;

    pub struct Lamp;

    pub struct Go;

    #[derive(Event)]
    pub enum Event {
        Go(Go),
    }

    pub enum Effect {
        OuterInit,
        MiddleInit,
        Moved,
    }

    #[state_machine(initial = State::start(), effect = Effect)]
    impl Lamp {
        #[state(exit_action = exit_start)]
        fn start(event: &Event) -> Outcome<Self> {
            match event {
                Event::Go(_) => Transition(Superstate::outer().into(), Effect::Moved),
            }
        }

        #[initial]
        fn outer_initial() -> (StateTarget<Self>, Effect) {
            (Superstate::middle(), Effect::OuterInit)
        }

        #[superstate(initial = outer_initial, entry_action = enter_outer)]
        fn outer() -> Outcome<Self> {
            Super
        }

        #[initial]
        fn middle_initial() -> (StateTarget<Self>, Effect) {
            (State::leaf().into(), Effect::MiddleInit)
        }

        #[superstate(superstate = outer, initial = middle_initial, entry_action = enter_middle)]
        fn middle() -> Outcome<Self> {
            Super
        }

        #[state(superstate = middle, entry_action = enter_leaf)]
        fn leaf() -> Outcome<Self> {
            Handled
        }

        #[action]
        fn exit_start() {
            trace::record("exit start");
        }

        #[action]
        fn enter_outer() {
            trace::record("enter outer");
        }

        #[action]
        fn enter_middle() {
            trace::record("enter middle");
        }

        #[action]
        fn enter_leaf() {
            trace::record("enter leaf");
        }

        #[effect_handler]
        fn apply(effect: &Effect) {
            trace::record(match effect {
                Effect::OuterInit => "outer initial effect",
                Effect::MiddleInit => "middle initial effect",
                Effect::Moved => "effect moved",
            });
        }
    }
}

#[test]
fn transition_to_outer_superstate_runs_nested_initial_effects() {
    let mut machine = nested::Lamp.uninitialized_state_machine().init(&mut ());

    trace::take();
    machine.handle(nested::Go, &mut ());

    assert_eq!(
        trace::take(),
        [
            "exit start",
            "effect moved",
            "enter outer",
            "outer initial effect",
            "enter middle",
            "middle initial effect",
            "enter leaf",
        ]
    );
}

// MARK: Shorthand

mod shorthand {
    use sotu::prelude::*;

    use super::trace;

    pub struct Lamp;

    pub enum Effect {
        Boot,
    }

    #[state_machine(initial = State::idle(), effect = Effect)]
    impl Lamp {
        #[state(entry_action = enter_idle)]
        fn idle() -> Outcome<Self> {
            Transition(State::idle().into(), Effect::Boot)
        }

        #[action]
        fn enter_idle() {
            trace::record("enter idle");
        }

        #[effect_handler]
        fn apply(effect: &Effect) {
            trace::record(match effect {
                Effect::Boot => "boot",
            });
        }
    }
}

#[test]
fn shorthand_initial_runs_no_initial_effect() {
    shorthand::Lamp.uninitialized_state_machine().init(&mut ());

    assert_eq!(trace::take(), ["enter idle"]);
}

// MARK: Ill-Formed Initial Targets

mod ill_formed {
    use sotu::prelude::*;

    pub struct Lamp;

    #[state_machine(
        initial = State::outside(),
        effect = Effect,
        state(derive(PartialEq, Debug))
    )]
    impl Lamp {
        #[state]
        fn outside() -> Outcome<Self> {
            Transition(State::outside().into(), Effect::Moved)
        }

        #[initial]
        fn broken_initial() -> (StateTarget<Self>, Effect) {
            (State::outside().into(), Effect::Moved)
        }

        #[superstate(initial = broken_initial)]
        fn broken() -> Outcome<Self> {
            Super
        }

        #[state(superstate = broken)]
        fn inside() -> Outcome<Self> {
            Handled
        }

        #[superstate(initial = State::deep())]
        fn outer() -> Outcome<Self> {
            Super
        }

        #[initial]
        fn inner_initial() -> (StateTarget<Self>, Effect) {
            (Superstate::outer(), Effect::Moved)
        }

        #[superstate(superstate = outer, initial = inner_initial)]
        fn inner() -> Outcome<Self> {
            Super
        }

        #[state(superstate = inner)]
        fn deep() -> Outcome<Self> {
            Handled
        }

        #[effect_handler]
        fn apply() {}
    }

    pub enum Effect {
        Moved,
    }
}

#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "initial transition to a target outside its composite")]
fn initial_target_outside_its_superstate_panics() {
    let _ = ill_formed::Superstate::broken();
}

// The leaf of this target lies inside the superstate, but the node the target
// names encloses it.
#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "initial transition to a target outside its composite")]
fn initial_target_naming_an_enclosing_superstate_panics() {
    let _ = ill_formed::Superstate::inner();
}

#[cfg(not(debug_assertions))]
#[test]
fn initial_target_outside_its_superstate_becomes_a_leaf_target() {
    assert_eq!(
        ill_formed::Superstate::broken(),
        StateTarget::new(ill_formed::State::outside())
    );
}

// MARK: Mount Inside A Superstate

mod mounting {
    use sotu::prelude::*;

    use super::trace;

    mod bulb {
        use sotu::prelude::*;

        use super::trace;

        #[derive(Default)]
        pub struct Bulb;

        #[state_machine(initial = State::glow())]
        impl Bulb {
            #[state(entry_action = enter_glow)]
            fn glow() -> Outcome<Self> {
                Handled
            }

            #[action]
            fn enter_glow() {
                trace::record("enter glow");
            }
        }
    }

    #[derive(Default)]
    pub struct Lamp {
        bulb: Option<bulb::Bulb>,
    }

    pub enum Effect {
        Powered,
    }

    #[state_machine(initial = start, effect = Effect)]
    impl Lamp {
        #[initial]
        fn start() -> (StateTarget<Self>, Effect) {
            (Superstate::powered(), Effect::Powered)
        }

        #[initial]
        fn powered_initial() -> (StateTarget<Self>, Effect) {
            (Superstate::socket(), Effect::Powered)
        }

        #[superstate(initial = powered_initial)]
        fn powered() -> Outcome<Self> {
            Super
        }

        #[submachine(
            machine = bulb::Bulb,
            field = bulb,
            superstate = powered,
            entry_action = enter_socket
        )]
        fn socket() -> Outcome<Self> {
            Super
        }

        #[action]
        fn enter_socket() {
            trace::record("enter socket");
        }

        #[effect_handler]
        fn apply(effect: &Effect) {
            trace::record(match effect {
                Effect::Powered => "powered effect",
            });
        }
    }
}

#[test]
fn superstate_initial_function_may_target_a_mount_inside_it() {
    mounting::Lamp::default()
        .uninitialized_state_machine()
        .init(&mut ());

    assert_eq!(
        trace::take(),
        [
            "powered effect",
            "powered effect",
            "enter socket",
            "enter glow"
        ]
    );
}
