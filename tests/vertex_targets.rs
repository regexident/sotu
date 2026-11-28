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
            LeafLocal,
            Outside,
        }

        #[state_machine(initial = State::start())]
        impl Nested {
            #[state(superstate = inner, entry_action = enter_start, exit_action = exit_start)]
            fn start(event: &Event) -> Outcome<State> {
                match event {
                    Event::LeafLocal => LocalTransition(State::goal().into()),
                    Event::Local | Event::External | Event::Outside => Super,
                }
            }

            #[state(superstate = inner, entry_action = enter_goal, exit_action = exit_goal)]
            fn goal(event: &Event) -> Outcome<State> {
                match event {
                    Event::Local | Event::External | Event::LeafLocal | Event::Outside => Super,
                }
            }

            #[superstate(superstate = outer, entry_action = enter_inner, exit_action = exit_inner)]
            fn inner(event: &Event) -> Outcome<State> {
                match event {
                    Event::Local | Event::External | Event::LeafLocal | Event::Outside => Super,
                }
            }

            #[superstate(entry_action = enter_outer, exit_action = exit_outer)]
            fn outer(event: &Event) -> Outcome<State> {
                match event {
                    Event::Local => LocalTransition(State::goal().into()),
                    Event::External => Transition(State::goal().into()),
                    Event::Outside => LocalTransition(State::away().into()),
                    Event::LeafLocal => Super,
                }
            }

            #[state(entry_action = enter_away, exit_action = exit_away)]
            fn away(event: &Event) -> Outcome<State> {
                match event {
                    Event::Local | Event::External | Event::LeafLocal | Event::Outside => Super,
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
            fn enter_away() {
                trace::record("enter away");
            }

            #[action]
            fn exit_away() {
                trace::record("exit away");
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

    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "local transition from a leaf state")]
    fn local_transition_from_leaf_panics() {
        let mut machine = nested_machine();

        machine.handle(nested::Event::LeafLocal, &mut ());
    }

    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "local transition to a target outside its source")]
    fn local_transition_to_outside_target_panics() {
        let mut machine = nested_machine();

        machine.handle(nested::Event::Outside, &mut ());
    }

    #[cfg(not(debug_assertions))]
    #[test]
    fn local_transition_from_leaf_behaves_externally() {
        let mut machine = nested_machine();

        machine.handle(nested::Event::LeafLocal, &mut ());

        assert_eq!(trace::take(), ["exit start", "enter goal"]);
    }

    #[cfg(not(debug_assertions))]
    #[test]
    fn local_transition_to_outside_target_behaves_externally() {
        let mut machine = nested_machine();

        machine.handle(nested::Event::Outside, &mut ());

        assert_eq!(
            trace::take(),
            ["exit start", "exit inner", "exit outer", "enter away"]
        );
    }
}
