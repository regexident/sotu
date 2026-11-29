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
            OwnSource,
        }

        #[state_machine(initial = State::start(), state(derive(Debug, PartialEq)))]
        impl Nested {
            #[state(superstate = inner, entry_action = enter_start, exit_action = exit_start)]
            fn start(event: &Event) -> Outcome<State> {
                match event {
                    Event::LeafLocal => LocalTransition(State::goal().into()),
                    Event::Local | Event::External | Event::Outside | Event::OwnSource => Super,
                }
            }

            #[state(superstate = inner, entry_action = enter_goal, exit_action = exit_goal)]
            fn goal(event: &Event) -> Outcome<State> {
                match event {
                    Event::Local
                    | Event::External
                    | Event::LeafLocal
                    | Event::Outside
                    | Event::OwnSource => Super,
                }
            }

            #[superstate(superstate = outer, entry_action = enter_inner, exit_action = exit_inner)]
            fn inner(event: &Event) -> Outcome<State> {
                match event {
                    Event::Local
                    | Event::External
                    | Event::LeafLocal
                    | Event::Outside
                    | Event::OwnSource => Super,
                }
            }

            #[superstate(
                initial = State::start(),
                entry_action = enter_outer,
                exit_action = exit_outer
            )]
            fn outer(event: &Event) -> Outcome<State> {
                match event {
                    Event::Local => LocalTransition(State::goal().into()),
                    Event::External => Transition(State::goal().into()),
                    Event::Outside => LocalTransition(State::away().into()),
                    Event::OwnSource => LocalTransition(Superstate::outer().into()),
                    Event::LeafLocal => Super,
                }
            }

            #[state(entry_action = enter_away, exit_action = exit_away)]
            fn away(event: &Event) -> Outcome<State> {
                match event {
                    Event::Local
                    | Event::External
                    | Event::LeafLocal
                    | Event::Outside
                    | Event::OwnSource => Super,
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

    mod framed_door {
        use sotu::prelude::*;

        use crate::common::trace;

        pub struct Door;

        impl Default for Door {
            fn default() -> Self {
                trace::record("door created");

                Self
            }
        }

        impl Drop for Door {
            fn drop(&mut self) {
                trace::record("door dropped");
            }
        }

        pub struct Close;

        #[derive(Event)]
        pub enum Event {
            Close(Close),
        }

        pub enum DoorExit {
            Closed,
        }

        #[state_machine(initial = State::opened(), exit_point = DoorExit)]
        impl Door {
            #[state(superstate = frame, entry_action = enter_opened, exit_action = exit_opened)]
            fn opened(event: &Event) -> Outcome<State, DoorExit> {
                match event {
                    Event::Close(_) => Transition(Target::ExitPoint(DoorExit::Closed)),
                }
            }

            #[superstate(entry_action = enter_frame, exit_action = exit_frame)]
            fn frame(event: &Event) -> Outcome<State, DoorExit> {
                match event {
                    Event::Close(_) => Super,
                }
            }

            #[action]
            fn enter_opened() {
                trace::record("enter opened");
            }

            #[action]
            fn exit_opened() {
                trace::record("exit opened");
            }

            #[action]
            fn enter_frame() {
                trace::record("enter frame");
            }

            #[action]
            fn exit_frame() {
                trace::record("exit frame");
            }
        }
    }

    mod exit_house {
        use sotu::prelude::*;

        use super::framed_door;

        /// A parent whose exit point handler answers the door's exit with a
        /// local transition if `keep` is set and with an external one otherwise.
        pub struct ExitHouse {
            pub door: Option<framed_door::Door>,
            pub keep: bool,
        }

        #[derive(Event)]
        pub enum Event {
            Close(framed_door::Close),
        }

        #[state_machine(initial = State::loading(framed_door::State::opened()))]
        impl ExitHouse {
            #[submachine(
                machine = framed_door::Door,
                field = door,
                exit_point_handler = door_exited
            )]
            fn loading(event: &Event) -> Outcome<State> {
                match event {
                    Event::Close(_) => Handled,
                }
            }

            #[exit_point_handler]
            fn door_exited(&self, exit_point: framed_door::DoorExit) -> Outcome<State> {
                let target = State::loading(framed_door::State::opened()).into();

                match (exit_point, self.keep) {
                    (framed_door::DoorExit::Closed, true) => LocalTransition(target),
                    (framed_door::DoorExit::Closed, false) => Transition(target),
                }
            }
        }
    }

    mod quitter {
        use sotu::prelude::*;

        use crate::common::trace;

        pub struct Quitter;

        pub enum Event {
            Quit,
        }

        #[derive(Debug, PartialEq)]
        pub enum Finished {
            Quit,
        }

        #[state_machine(initial = State::running(), exit_point = Finished)]
        impl Quitter {
            #[state(exit_action = exit_running)]
            fn running(event: &Event) -> Outcome<State, Finished> {
                match event {
                    Event::Quit => LocalTransition(Target::ExitPoint(Finished::Quit)),
                }
            }

            #[action]
            fn exit_running() {
                trace::record("exit running");
            }
        }
    }

    mod ancestor {
        use sotu::prelude::*;

        use crate::common::trace;

        pub struct Ancestor;

        pub enum Event {
            Restart,
        }

        #[state_machine(initial = State::deep(), state(derive(Debug, PartialEq)))]
        impl Ancestor {
            #[state(superstate = inner, entry_action = enter_deep, exit_action = exit_deep)]
            fn deep(event: &Event) -> Outcome<State> {
                match event {
                    Event::Restart => Transition(Superstate::outer().into()),
                }
            }

            #[superstate(superstate = outer, entry_action = enter_inner, exit_action = exit_inner)]
            fn inner(event: &Event) -> Outcome<State> {
                match event {
                    Event::Restart => Super,
                }
            }

            #[superstate(
                initial = State::default_leaf(),
                entry_action = enter_outer,
                exit_action = exit_outer
            )]
            fn outer(event: &Event) -> Outcome<State> {
                match event {
                    Event::Restart => Super,
                }
            }

            #[state(
                superstate = outer,
                entry_action = enter_default_leaf,
                exit_action = exit_default_leaf
            )]
            fn default_leaf(event: &Event) -> Outcome<State> {
                match event {
                    Event::Restart => Super,
                }
            }

            #[action]
            fn enter_deep() {
                trace::record("enter deep");
            }

            #[action]
            fn exit_deep() {
                trace::record("exit deep");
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

            #[action]
            fn enter_default_leaf() {
                trace::record("enter default_leaf");
            }

            #[action]
            fn exit_default_leaf() {
                trace::record("exit default_leaf");
            }
        }
    }

    /// Return an initialized `Ancestor` machine in `deep`, with an empty trace.
    fn ancestor_machine() -> InitializedStateMachine<ancestor::Ancestor> {
        let machine = ancestor::Ancestor
            .uninitialized_state_machine()
            .init(&mut ());

        trace::take();

        machine
    }

    /// Return an initialized `Nested` machine in `start`, with an empty trace.
    fn nested_machine() -> InitializedStateMachine<nested::Nested> {
        let machine = nested::Nested.uninitialized_state_machine().init(&mut ());

        trace::take();

        machine
    }

    /// Return an initialized `Quitter` machine in `running`, with an empty
    /// trace.
    fn quitter_machine() -> InitializedStateMachine<quitter::Quitter> {
        let machine = quitter::Quitter.uninitialized_state_machine().init(&mut ());

        trace::take();

        machine
    }

    /// Return an initialized `ExitHouse` machine with its door opened, with an
    /// empty trace.
    fn exit_house_machine(keep: bool) -> InitializedStateMachine<exit_house::ExitHouse> {
        let machine = exit_house::ExitHouse { door: None, keep }
            .uninitialized_state_machine()
            .init(&mut ());

        trace::take();

        machine
    }

    #[test]
    fn generated_initial_names_initial_leaf() {
        assert_eq!(
            <nested::Nested as sotu::blocking::IntoStateMachine>::initial(),
            StateTarget::from(nested::State::start())
        );
    }

    #[test]
    fn superstate_constructor_names_its_vertex() {
        assert_ne!(
            ancestor::Superstate::outer(),
            StateTarget::from(ancestor::State::default_leaf())
        );
        assert_eq!(
            ancestor::Superstate::outer().into_leaf(),
            ancestor::State::default_leaf()
        );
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

    #[test]
    fn exit_point_handler_transition_recreates_instance() {
        let mut machine = exit_house_machine(false);

        machine.handle(framed_door::Close, &mut ());

        assert_eq!(
            trace::take(),
            [
                "exit opened",
                "exit frame",
                "door dropped",
                "door created",
                "enter frame",
                "enter opened",
            ]
        );
    }

    #[test]
    fn exit_point_handler_local_transition_keeps_instance() {
        let mut machine = exit_house_machine(true);

        machine.handle(framed_door::Close, &mut ());

        assert_eq!(
            trace::take(),
            ["exit opened", "exit frame", "enter frame", "enter opened"]
        );
    }

    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "local transition to an exit point")]
    fn local_transition_to_exit_point_panics() {
        let mut machine = quitter_machine();

        machine.handle(quitter::Event::Quit, &mut ());
    }

    #[cfg(not(debug_assertions))]
    #[test]
    fn local_transition_to_exit_point_terminates() {
        let mut machine = quitter_machine();

        assert_eq!(
            machine.handle(quitter::Event::Quit, &mut ()),
            Some(&Termination::Exited(quitter::Finished::Quit))
        );
        assert_eq!(trace::take(), ["exit running"]);
        assert!(machine.is_terminated());
    }

    #[test]
    fn ancestor_target_is_exited_and_entered() {
        let mut machine = ancestor_machine();

        machine.handle(ancestor::Event::Restart, &mut ());

        assert_eq!(
            trace::take(),
            [
                "exit deep",
                "exit inner",
                "exit outer",
                "enter outer",
                "enter default_leaf",
            ]
        );
    }

    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "local transition to its own source")]
    fn local_transition_to_own_source_panics() {
        let mut machine = nested_machine();

        machine.handle(nested::Event::OwnSource, &mut ());
    }

    #[cfg(not(debug_assertions))]
    #[test]
    fn local_transition_to_own_source_behaves_externally() {
        let mut machine = nested_machine();

        machine.handle(nested::Event::OwnSource, &mut ());

        assert_eq!(
            trace::take(),
            [
                "exit start",
                "exit inner",
                "exit outer",
                "enter outer",
                "enter inner",
                "enter start",
            ]
        );
    }
}

#[cfg(feature = "async")]
mod awaitable {
    use futures::executor::block_on;
    use sotu::awaitable::InitializedStateMachine;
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
            OwnSource,
        }

        #[state_machine(
            initial = State::start(),
            state(derive(Debug, PartialEq)),
            awaitable
        )]
        impl Nested {
            #[state(superstate = inner, entry_action = enter_start, exit_action = exit_start)]
            fn start(event: &Event) -> Outcome<State> {
                match event {
                    Event::LeafLocal => LocalTransition(State::goal().into()),
                    Event::Local | Event::External | Event::Outside | Event::OwnSource => Super,
                }
            }

            #[state(superstate = inner, entry_action = enter_goal, exit_action = exit_goal)]
            fn goal(event: &Event) -> Outcome<State> {
                match event {
                    Event::Local
                    | Event::External
                    | Event::LeafLocal
                    | Event::Outside
                    | Event::OwnSource => Super,
                }
            }

            #[superstate(superstate = outer, entry_action = enter_inner, exit_action = exit_inner)]
            fn inner(event: &Event) -> Outcome<State> {
                match event {
                    Event::Local
                    | Event::External
                    | Event::LeafLocal
                    | Event::Outside
                    | Event::OwnSource => Super,
                }
            }

            #[superstate(
                initial = State::start(),
                entry_action = enter_outer,
                exit_action = exit_outer
            )]
            fn outer(event: &Event) -> Outcome<State> {
                match event {
                    Event::Local => LocalTransition(State::goal().into()),
                    Event::External => Transition(State::goal().into()),
                    Event::Outside => LocalTransition(State::away().into()),
                    Event::OwnSource => LocalTransition(Superstate::outer().into()),
                    Event::LeafLocal => Super,
                }
            }

            #[state(entry_action = enter_away, exit_action = exit_away)]
            fn away(event: &Event) -> Outcome<State> {
                match event {
                    Event::Local
                    | Event::External
                    | Event::LeafLocal
                    | Event::Outside
                    | Event::OwnSource => Super,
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

    mod framed_door {
        use sotu::prelude::*;

        use crate::common::trace;

        pub struct Door;

        impl Default for Door {
            fn default() -> Self {
                trace::record("door created");

                Self
            }
        }

        impl Drop for Door {
            fn drop(&mut self) {
                trace::record("door dropped");
            }
        }

        pub struct Close;

        #[derive(Event)]
        pub enum Event {
            Close(Close),
        }

        pub enum DoorExit {
            Closed,
        }

        #[state_machine(initial = State::opened(), exit_point = DoorExit, awaitable)]
        impl Door {
            #[state(superstate = frame, entry_action = enter_opened, exit_action = exit_opened)]
            fn opened(event: &Event) -> Outcome<State, DoorExit> {
                match event {
                    Event::Close(_) => Transition(Target::ExitPoint(DoorExit::Closed)),
                }
            }

            #[superstate(entry_action = enter_frame, exit_action = exit_frame)]
            fn frame(event: &Event) -> Outcome<State, DoorExit> {
                match event {
                    Event::Close(_) => Super,
                }
            }

            #[action]
            fn enter_opened() {
                trace::record("enter opened");
            }

            #[action]
            fn exit_opened() {
                trace::record("exit opened");
            }

            #[action]
            fn enter_frame() {
                trace::record("enter frame");
            }

            #[action]
            fn exit_frame() {
                trace::record("exit frame");
            }
        }
    }

    mod exit_house {
        use sotu::prelude::*;

        use super::framed_door;

        /// A parent whose exit point handler answers the door's exit with a
        /// local transition if `keep` is set and with an external one otherwise.
        pub struct ExitHouse {
            pub door: Option<framed_door::Door>,
            pub keep: bool,
        }

        pub struct Recreate;

        pub struct Keep;

        #[derive(Event)]
        pub enum Event {
            Close(framed_door::Close),
            Recreate(Recreate),
            Keep(Keep),
        }

        #[state_machine(initial = State::loading(framed_door::State::opened()), awaitable)]
        impl ExitHouse {
            #[submachine(
                machine = framed_door::Door,
                field = door,
                exit_point_handler = door_exited
            )]
            fn loading(event: &Event) -> Outcome<State> {
                match event {
                    Event::Close(_) => Handled,
                    Event::Recreate(_) => {
                        Transition(State::loading(framed_door::State::opened()).into())
                    }
                    Event::Keep(_) => {
                        LocalTransition(State::loading(framed_door::State::opened()).into())
                    }
                }
            }

            #[exit_point_handler]
            fn door_exited(&self, exit_point: framed_door::DoorExit) -> Outcome<State> {
                let target = State::loading(framed_door::State::opened()).into();

                match (exit_point, self.keep) {
                    (framed_door::DoorExit::Closed, true) => LocalTransition(target),
                    (framed_door::DoorExit::Closed, false) => Transition(target),
                }
            }
        }
    }

    mod quitter {
        use sotu::prelude::*;

        use crate::common::trace;

        pub struct Quitter;

        pub enum Event {
            Quit,
        }

        #[derive(Debug, PartialEq)]
        pub enum Finished {
            Quit,
        }

        #[state_machine(initial = State::running(), exit_point = Finished, awaitable)]
        impl Quitter {
            #[state(exit_action = exit_running)]
            fn running(event: &Event) -> Outcome<State, Finished> {
                match event {
                    Event::Quit => LocalTransition(Target::ExitPoint(Finished::Quit)),
                }
            }

            #[action]
            fn exit_running() {
                trace::record("exit running");
            }
        }
    }

    mod ancestor {
        use sotu::prelude::*;

        use crate::common::trace;

        pub struct Ancestor;

        pub enum Event {
            Restart,
        }

        #[state_machine(
            initial = State::deep(),
            state(derive(Debug, PartialEq)),
            awaitable
        )]
        impl Ancestor {
            #[state(superstate = inner, entry_action = enter_deep, exit_action = exit_deep)]
            fn deep(event: &Event) -> Outcome<State> {
                match event {
                    Event::Restart => Transition(Superstate::outer().into()),
                }
            }

            #[superstate(superstate = outer, entry_action = enter_inner, exit_action = exit_inner)]
            fn inner(event: &Event) -> Outcome<State> {
                match event {
                    Event::Restart => Super,
                }
            }

            #[superstate(
                initial = State::default_leaf(),
                entry_action = enter_outer,
                exit_action = exit_outer
            )]
            fn outer(event: &Event) -> Outcome<State> {
                match event {
                    Event::Restart => Super,
                }
            }

            #[state(
                superstate = outer,
                entry_action = enter_default_leaf,
                exit_action = exit_default_leaf
            )]
            fn default_leaf(event: &Event) -> Outcome<State> {
                match event {
                    Event::Restart => Super,
                }
            }

            #[action]
            fn enter_deep() {
                trace::record("enter deep");
            }

            #[action]
            fn exit_deep() {
                trace::record("exit deep");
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

            #[action]
            fn enter_default_leaf() {
                trace::record("enter default_leaf");
            }

            #[action]
            fn exit_default_leaf() {
                trace::record("exit default_leaf");
            }
        }
    }

    /// Return an initialized `Ancestor` machine in `deep`, with an empty trace.
    fn ancestor_machine() -> InitializedStateMachine<ancestor::Ancestor> {
        let machine = block_on(
            ancestor::Ancestor
                .uninitialized_state_machine()
                .init(&mut ()),
        );

        trace::take();

        machine
    }

    /// Return an initialized `Nested` machine in `start`, with an empty trace.
    fn nested_machine() -> InitializedStateMachine<nested::Nested> {
        let machine = block_on(nested::Nested.uninitialized_state_machine().init(&mut ()));

        trace::take();

        machine
    }

    /// Return an initialized `Quitter` machine in `running`, with an empty
    /// trace.
    fn quitter_machine() -> InitializedStateMachine<quitter::Quitter> {
        let machine = block_on(quitter::Quitter.uninitialized_state_machine().init(&mut ()));

        trace::take();

        machine
    }

    /// Return an initialized `ExitHouse` machine with its door opened, with an
    /// empty trace.
    fn exit_house_machine(keep: bool) -> InitializedStateMachine<exit_house::ExitHouse> {
        let machine = block_on(
            exit_house::ExitHouse { door: None, keep }
                .uninitialized_state_machine()
                .init(&mut ()),
        );

        trace::take();

        machine
    }

    #[test]
    fn generated_initial_names_initial_leaf() {
        assert_eq!(
            <nested::Nested as sotu::awaitable::IntoStateMachine>::initial(),
            StateTarget::from(nested::State::start())
        );
    }

    #[test]
    fn superstate_constructor_names_its_vertex() {
        assert_ne!(
            ancestor::Superstate::outer(),
            StateTarget::from(ancestor::State::default_leaf())
        );
        assert_eq!(
            ancestor::Superstate::outer().into_leaf(),
            ancestor::State::default_leaf()
        );
    }

    #[test]
    fn local_transition_exits_every_node_inside_source() {
        let mut machine = nested_machine();

        block_on(machine.handle(nested::Event::Local, &mut ()));

        assert_eq!(
            trace::take(),
            ["exit start", "exit inner", "enter inner", "enter goal"]
        );
    }

    #[test]
    fn external_transition_into_source_reenters_source() {
        let mut machine = nested_machine();

        block_on(machine.handle(nested::Event::External, &mut ()));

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

        block_on(machine.handle(nested::Event::LeafLocal, &mut ()));
    }

    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "local transition to a target outside its source")]
    fn local_transition_to_outside_target_panics() {
        let mut machine = nested_machine();

        block_on(machine.handle(nested::Event::Outside, &mut ()));
    }

    #[cfg(not(debug_assertions))]
    #[test]
    fn local_transition_from_leaf_behaves_externally() {
        let mut machine = nested_machine();

        block_on(machine.handle(nested::Event::LeafLocal, &mut ()));

        assert_eq!(trace::take(), ["exit start", "enter goal"]);
    }

    #[cfg(not(debug_assertions))]
    #[test]
    fn local_transition_to_outside_target_behaves_externally() {
        let mut machine = nested_machine();

        block_on(machine.handle(nested::Event::Outside, &mut ()));

        assert_eq!(
            trace::take(),
            ["exit start", "exit inner", "exit outer", "enter away"]
        );
    }

    #[test]
    fn mount_handler_transition_recreates_instance() {
        let mut machine = exit_house_machine(false);

        block_on(machine.handle(exit_house::Recreate, &mut ()));

        assert_eq!(
            trace::take(),
            [
                "exit opened",
                "exit frame",
                "door dropped",
                "door created",
                "enter frame",
                "enter opened",
            ]
        );
    }

    #[test]
    fn mount_handler_local_transition_keeps_instance() {
        let mut machine = exit_house_machine(false);

        block_on(machine.handle(exit_house::Keep, &mut ()));

        assert_eq!(
            trace::take(),
            ["exit opened", "exit frame", "enter frame", "enter opened"]
        );
    }

    #[test]
    fn exit_point_handler_transition_recreates_instance() {
        let mut machine = exit_house_machine(false);

        block_on(machine.handle(framed_door::Close, &mut ()));

        assert_eq!(
            trace::take(),
            [
                "exit opened",
                "exit frame",
                "door dropped",
                "door created",
                "enter frame",
                "enter opened",
            ]
        );
    }

    #[test]
    fn exit_point_handler_local_transition_keeps_instance() {
        let mut machine = exit_house_machine(true);

        block_on(machine.handle(framed_door::Close, &mut ()));

        assert_eq!(
            trace::take(),
            ["exit opened", "exit frame", "enter frame", "enter opened"]
        );
    }

    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "local transition to an exit point")]
    fn local_transition_to_exit_point_panics() {
        let mut machine = quitter_machine();

        block_on(machine.handle(quitter::Event::Quit, &mut ()));
    }

    #[cfg(not(debug_assertions))]
    #[test]
    fn local_transition_to_exit_point_terminates() {
        let mut machine = quitter_machine();

        assert_eq!(
            block_on(machine.handle(quitter::Event::Quit, &mut ())),
            Some(&Termination::Exited(quitter::Finished::Quit))
        );
        assert_eq!(trace::take(), ["exit running"]);
        assert!(machine.is_terminated());
    }

    #[test]
    fn ancestor_target_is_exited_and_entered() {
        let mut machine = ancestor_machine();

        block_on(machine.handle(ancestor::Event::Restart, &mut ()));

        assert_eq!(
            trace::take(),
            [
                "exit deep",
                "exit inner",
                "exit outer",
                "enter outer",
                "enter default_leaf",
            ]
        );
    }

    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "local transition to its own source")]
    fn local_transition_to_own_source_panics() {
        let mut machine = nested_machine();

        block_on(machine.handle(nested::Event::OwnSource, &mut ()));
    }

    #[cfg(not(debug_assertions))]
    #[test]
    fn local_transition_to_own_source_behaves_externally() {
        let mut machine = nested_machine();

        block_on(machine.handle(nested::Event::OwnSource, &mut ()));

        assert_eq!(
            trace::take(),
            [
                "exit start",
                "exit inner",
                "exit outer",
                "enter outer",
                "enter inner",
                "enter start",
            ]
        );
    }
}
