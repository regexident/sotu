mod common;

use common::trace;
use sotu::prelude::*;

// MARK: Events

pub struct Start;

#[derive(Event)]
pub enum Event {
    Start(Start),
}

#[derive(Copy, Clone, PartialEq, Debug)]
pub enum Log {
    Started(u8),
}

// MARK: Machines

mod stored {
    use sotu::prelude::*;

    use super::{Event, Log, trace};

    /// A washer whose effect handler keeps every effect it receives.
    pub struct Washer {
        pub cycles: u8,
        pub applied: Vec<Log>,
    }

    #[state_machine(initial = State::idle(), effect = Log)]
    impl Washer {
        #[state(exit_action = exit_idle)]
        fn idle(&mut self, event: &Event) -> Outcome<Self> {
            match event {
                Event::Start(_) => {
                    self.cycles += 1;

                    Transition(State::washing().into(), Log::Started(self.cycles))
                }
            }
        }

        #[state(entry_action = enter_washing)]
        fn washing(event: &Event) -> Outcome<Self> {
            match event {
                Event::Start(_) => Handled,
            }
        }

        #[action]
        fn exit_idle() {
            trace::record("exit idle");
        }

        #[action]
        fn enter_washing() {
            trace::record("enter washing");
        }

        #[effect_handler]
        fn apply(&mut self, effect: &Log) {
            self.applied.push(*effect);
            trace::record("effect");
        }
    }
}

mod renamed {
    use sotu::prelude::*;

    use super::{Event, Log, trace};

    /// A washer whose effect handler takes only the effect, under another name.
    pub struct Washer;

    #[state_machine(initial = State::idle(), effect = Log, effect_identifier = change)]
    impl Washer {
        #[state(exit_action = exit_idle)]
        fn idle(event: &Event) -> Outcome<Self> {
            match event {
                Event::Start(_) => Transition(State::washing().into(), Log::Started(1)),
            }
        }

        #[state(entry_action = enter_washing)]
        fn washing(event: &Event) -> Outcome<Self> {
            match event {
                Event::Start(_) => Handled,
            }
        }

        #[action]
        fn exit_idle() {
            trace::record("exit idle");
        }

        #[action]
        fn enter_washing() {
            trace::record("enter washing");
        }

        #[effect_handler]
        fn apply(change: &Log) {
            trace::record(match change {
                Log::Started(_) => "effect started",
            });
        }
    }
}

// MARK: Tests

#[test]
fn generated_effect_runs_between_exit_and_entry_actions() {
    let washer = stored::Washer {
        cycles: 0,
        applied: vec![],
    };
    let mut machine = washer.uninitialized_state_machine().init(&mut ());

    trace::take();

    machine.handle(Start, &mut ());

    assert_eq!(trace::take(), ["exit idle", "effect", "enter washing"]);
    assert_eq!(machine.applied, [Log::Started(1)]);
}

#[test]
fn effect_handler_without_receiver_receives_the_renamed_effect() {
    let mut machine = renamed::Washer.uninitialized_state_machine().init(&mut ());

    trace::take();

    machine.handle(Start, &mut ());

    assert_eq!(
        trace::take(),
        ["exit idle", "effect started", "enter washing"]
    );
}
