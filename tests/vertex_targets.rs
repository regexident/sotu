mod common;

mod blocking {
    use sotu::prelude::*;

    use crate::common::trace;

    mod nested {
        use sotu::prelude::*;

        use crate::common::trace;

        pub struct Nested;

        pub enum Event {
            Local,
            External,
        }

        #[state_machine(initial = State::start())]
        impl Nested {
            #[state(superstate = inner, entry_action = enter_start, exit_action = exit_start)]
            fn start(event: &Event) -> Outcome<State> {
                match event {
                    Event::Local | Event::External => Super,
                }
            }

            #[state(superstate = inner, entry_action = enter_goal, exit_action = exit_goal)]
            fn goal(event: &Event) -> Outcome<State> {
                match event {
                    Event::Local | Event::External => Super,
                }
            }

            #[superstate(superstate = outer, entry_action = enter_inner, exit_action = exit_inner)]
            fn inner(event: &Event) -> Outcome<State> {
                match event {
                    Event::Local | Event::External => Super,
                }
            }

            #[superstate(entry_action = enter_outer, exit_action = exit_outer)]
            fn outer(event: &Event) -> Outcome<State> {
                match event {
                    Event::Local => LocalTransition(State::goal().into()),
                    Event::External => Transition(State::goal().into()),
                }
            }

            #[action]
            fn enter_start() {
                trace::record("enter start");
            }

            #[action]
            fn exit_start() {
                trace::record("exit start");
            }

            #[action]
            fn enter_goal() {
                trace::record("enter goal");
            }

            #[action]
            fn exit_goal() {
                trace::record("exit goal");
            }

            #[action]
            fn enter_inner() {
                trace::record("enter inner");
            }

            #[action]
            fn exit_inner() {
                trace::record("exit inner");
            }

            #[action]
            fn enter_outer() {
                trace::record("enter outer");
            }

            #[action]
            fn exit_outer() {
                trace::record("exit outer");
            }
        }
    }

    /// Return an initialized `Nested` machine in `start`, with an empty trace.
    fn nested_machine() -> InitializedStateMachine<nested::Nested> {
        let machine = nested::Nested.uninitialized_state_machine().init(&mut ());

        trace::take();

        machine
    }

    #[test]
    fn local_transition_exits_every_node_inside_source() {
        let mut machine = nested_machine();

        machine.handle(nested::Event::Local, &mut ());

        assert_eq!(
            trace::take(),
            ["exit start", "exit inner", "enter inner", "enter goal"]
        );
    }

    #[test]
    fn external_transition_into_source_reenters_source() {
        let mut machine = nested_machine();

        machine.handle(nested::Event::External, &mut ());

        assert_eq!(
            trace::take(),
            [
                "exit start",
                "exit inner",
                "exit outer",
                "enter outer",
                "enter inner",
                "enter goal",
            ]
        );
    }
}
