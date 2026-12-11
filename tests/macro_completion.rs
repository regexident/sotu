mod common;

use common::trace;
use sotu::prelude::*;

// MARK: Washer

// `rinsing` counts its rinses on completion and moves on to `spinning` unless
// an extra rinse is due. `spinning` and `parked` share the completion function
// `settle`. `washing` enters its final state `washed` through its initial
// transition, so entering `washing` completes it at once.

mod washer {
    use sotu::prelude::*;

    use super::trace;

    #[derive(Default)]
    pub struct Washer {
        pub extra_rinse: bool,
    }

    pub struct Start;

    pub struct Finish;

    #[derive(Event)]
    pub enum Event {
        Start(Start),
        Finish(Finish),
    }

    pub enum Effect {
        Spin,
    }

    #[state_machine(
        initial = State::idle(),
        context = (),
        effect = Effect,
        state(derive(Debug, PartialEq))
    )]
    impl Washer {
        #[effect_handler]
        fn apply(effect: &Effect) {
            match effect {
                Effect::Spin => trace::record("effect spin"),
            }
        }

        #[state]
        fn idle(event: &Event) -> Outcome<Self> {
            match event {
                Event::Start(_) => Transition(State::rinsing(1).into(), Effect::Spin),
                Event::Finish(_) => Transition(Superstate::washing().into(), Effect::Spin),
            }
        }

        #[state(completion = rinsing_done, entry_action = enter_rinsing)]
        #[expect(
            unused_variables,
            reason = "the input declares the field of the variant"
        )]
        fn rinsing(count: &mut u8) -> Outcome<Self> {
            Super
        }

        #[completion]
        #[expect(
            unused_variables,
            reason = "taking the context checks that it is passed"
        )]
        fn rinsing_done(&mut self, count: &mut u8, context: &mut ()) -> Outcome<Self> {
            trace::record("complete rinsing");

            *count += 1;

            if self.extra_rinse {
                Handled
            } else {
                Transition(State::spinning().into(), Effect::Spin)
            }
        }

        #[action]
        fn enter_rinsing() {
            trace::record("enter rinsing");
        }

        #[state(completion = settle)]
        fn spinning(event: &Event) -> Outcome<Self> {
            match event {
                Event::Start(_) => Transition(State::parked().into(), Effect::Spin),
                Event::Finish(_) => Handled,
            }
        }

        #[state(completion = settle)]
        fn parked() -> Outcome<Self> {
            Handled
        }

        #[completion]
        fn settle() -> Outcome<Self> {
            trace::record("settle");

            Handled
        }

        #[superstate(initial = State::washed(), completion = washing_done)]
        fn washing() -> Outcome<Self> {
            Super
        }

        #[final_state(superstate = washing)]
        fn washed() {}

        #[completion]
        fn washing_done() -> Outcome<Self> {
            trace::record("complete washing");

            Transition(State::idle().into(), Effect::Spin)
        }
    }
}

#[test]
fn generated_leaf_completion_runs_with_receiver_storage_and_context() {
    let mut machine = washer::Washer::default().state_machine();

    machine.handle(washer::Start, &mut ());

    assert_eq!(
        trace::take(),
        [
            "effect spin",
            "enter rinsing",
            "complete rinsing",
            "effect spin",
            "settle"
        ]
    );
    assert_eq!(machine.state(), &washer::State::Spinning {});
}

#[test]
fn generated_completion_returning_handled_stays() {
    let mut machine = washer::Washer { extra_rinse: true }.state_machine();

    machine.handle(washer::Start, &mut ());

    assert_eq!(machine.state(), &washer::State::Rinsing { count: 2 });
    assert_eq!(
        trace::take(),
        ["effect spin", "enter rinsing", "complete rinsing"]
    );
}

#[test]
fn superstate_entered_into_its_final_state_completes() {
    let mut machine = washer::Washer::default().state_machine();

    machine.handle(washer::Finish, &mut ());

    assert_eq!(
        trace::take(),
        ["effect spin", "complete washing", "effect spin"]
    );
    assert_eq!(machine.state(), &washer::State::Idle {});
}

#[test]
fn completion_function_shared_by_two_nodes_runs_for_each() {
    let mut machine = washer::Washer::default().state_machine();

    machine.handle(washer::Start, &mut ());
    trace::take();

    machine.handle(washer::Start, &mut ());

    assert_eq!(trace::take(), ["effect spin", "settle"]);
    assert_eq!(machine.state(), &washer::State::Parked {});
}

// MARK: Awaitable Washer

// The washer above with an `async` completion function in place of the
// `awaitable` key, sharing its events and effects.

#[cfg(feature = "async")]
mod awaitable {
    use futures::executor::block_on;
    use sotu::prelude::*;

    use super::trace;
    use super::washer::Start;

    mod washer {
        use sotu::prelude::*;

        use super::super::washer::{Effect, Event};
        use super::trace;

        #[derive(Default)]
        pub struct Washer {
            pub extra_rinse: bool,
        }

        #[state_machine(
            initial = State::idle(),
            context = (),
            effect = Effect,
            state(derive(Debug, PartialEq))
        )]
        impl Washer {
            #[effect_handler]
            fn apply(effect: &Effect) {
                match effect {
                    Effect::Spin => trace::record("effect spin"),
                }
            }

            #[state]
            fn idle(event: &Event) -> Outcome<Self> {
                match event {
                    Event::Start(_) => Transition(State::rinsing(1).into(), Effect::Spin),
                    Event::Finish(_) => Transition(Superstate::washing().into(), Effect::Spin),
                }
            }

            #[state(completion = rinsing_done, entry_action = enter_rinsing)]
            #[expect(
                unused_variables,
                reason = "the input declares the field of the variant"
            )]
            fn rinsing(count: &mut u8) -> Outcome<Self> {
                Super
            }

            #[completion]
            #[expect(
                unused_variables,
                reason = "taking the context checks that it is passed"
            )]
            async fn rinsing_done(&mut self, count: &mut u8, context: &mut ()) -> Outcome<Self> {
                trace::record("complete rinsing");

                *count += 1;

                if self.extra_rinse {
                    Handled
                } else {
                    Transition(State::spinning().into(), Effect::Spin)
                }
            }

            #[action]
            fn enter_rinsing() {
                trace::record("enter rinsing");
            }

            #[state(completion = settle)]
            fn spinning(event: &Event) -> Outcome<Self> {
                match event {
                    Event::Start(_) => Transition(State::parked().into(), Effect::Spin),
                    Event::Finish(_) => Handled,
                }
            }

            #[state(completion = settle)]
            fn parked() -> Outcome<Self> {
                Handled
            }

            #[completion]
            fn settle() -> Outcome<Self> {
                trace::record("settle");

                Handled
            }

            #[superstate(initial = State::washed(), completion = washing_done)]
            fn washing() -> Outcome<Self> {
                Super
            }

            #[final_state(superstate = washing)]
            fn washed() {}

            #[completion]
            fn washing_done() -> Outcome<Self> {
                trace::record("complete washing");

                Transition(State::idle().into(), Effect::Spin)
            }
        }
    }

    #[test]
    fn async_completion_function_is_awaited() {
        let mut machine = washer::Washer::default().state_machine();

        block_on(machine.handle(Start, &mut ()));

        assert_eq!(
            trace::take(),
            [
                "effect spin",
                "enter rinsing",
                "complete rinsing",
                "effect spin",
                "settle"
            ]
        );
        assert_eq!(machine.state(), &washer::State::Spinning {});
    }
}
