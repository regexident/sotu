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
