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
    }

    #[state_machine(initial = start, effect = Effect)]
    impl Lamp {
        #[initial]
        fn start() -> (StateTarget<Self>, Effect) {
            (Superstate::powered(), Effect::Boot("lamp"))
        }

        #[superstate(initial = State::on(), entry_action = enter_powered)]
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
            });
        }
    }
}

#[test]
fn machine_initial_function_runs_its_effect_before_entering() {
    lamp::Lamp.uninitialized_state_machine().init(&mut ());

    assert_eq!(trace::take(), ["boot lamp", "enter powered", "enter on"]);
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
