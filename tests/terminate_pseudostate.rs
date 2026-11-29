mod common;

mod blocking {
    use sotu::blocking::InitializedStateMachine;
    use sotu::prelude::*;

    use crate::common::trace;

    mod halting {
        use sotu::prelude::*;

        use crate::common::trace;

        pub struct Halting;

        pub enum Event {
            Halt,
            Advance,
            LocalHalt,
        }

        #[state_machine(
            initial = State::running(),
            state(derive(Debug, PartialEq)),
            before_transition = Self::before_transition,
            after_transition = Self::after_transition
        )]
        impl Halting {
            fn before_transition(&mut self, _source: &State, _target: &State) {
                trace::record("before transition");
            }

            fn after_transition(&mut self, _source: &State, _target: &State) {
                trace::record("after transition");
            }

            #[state(superstate = outer, entry_action = enter_running, exit_action = exit_running)]
            fn running(event: &Event) -> Outcome<State> {
                trace::record("running handles");

                match event {
                    Event::Halt => Transition(Target::Terminate),
                    Event::Advance => Transition(State::resting().into()),
                    Event::LocalHalt => Super,
                }
            }

            #[superstate(entry_action = enter_outer, exit_action = exit_outer)]
            fn outer(event: &Event) -> Outcome<State> {
                trace::record("outer handles");

                match event {
                    Event::LocalHalt => LocalTransition(Target::Terminate),
                    Event::Halt | Event::Advance => Super,
                }
            }

            #[state(entry_action = enter_resting, exit_action = exit_resting)]
            fn resting() -> Outcome<State> {
                Handled
            }

            #[action]
            fn enter_running() {
                trace::record("enter running");
            }

            #[action]
            fn exit_running() {
                trace::record("exit running");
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
            fn enter_resting() {
                trace::record("enter resting");
            }

            #[action]
            fn exit_resting() {
                trace::record("exit resting");
            }
        }
    }

    /// Return an initialized `Halting` machine in `running`, with an empty
    /// trace.
    fn halting_machine() -> InitializedStateMachine<halting::Halting> {
        let machine = halting::Halting.uninitialized_state_machine().init(&mut ());

        trace::take();

        machine
    }

    #[test]
    fn terminate_from_leaf_runs_no_exit_action() {
        let mut machine = halting_machine();

        assert_eq!(
            machine.handle(halting::Event::Halt, &mut ()),
            Some(&Termination::Terminated)
        );
        assert_eq!(trace::take(), ["running handles"]);
        assert!(machine.is_terminated());
        assert_eq!(machine.termination(), Some(&Termination::Terminated));
        assert_eq!(machine.state(), &halting::State::Running {});
    }

    #[test]
    fn terminated_machine_ignores_events() {
        let mut machine = halting_machine();

        machine.handle(halting::Event::Halt, &mut ());
        trace::take();

        assert_eq!(machine.handle(halting::Event::Advance, &mut ()), None);
        assert!(trace::take().is_empty());
        assert_eq!(machine.state(), &halting::State::Running {});
        assert_eq!(machine.termination(), Some(&Termination::Terminated));
    }

    #[test]
    fn restart_after_terminate_reenters_initial_state() {
        let mut machine = halting_machine();

        machine.handle(halting::Event::Halt, &mut ());
        trace::take();

        machine.restart(&mut ());

        assert_eq!(trace::take(), ["enter outer", "enter running"]);
        assert_eq!(machine.termination(), None);
        assert!(!machine.is_terminated());
        assert_eq!(machine.state(), &halting::State::Running {});
    }

    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "local transition to the terminate pseudostate")]
    fn local_transition_to_terminate_panics() {
        let mut machine = halting_machine();

        machine.handle(halting::Event::LocalHalt, &mut ());
    }

    #[cfg(not(debug_assertions))]
    #[test]
    fn local_transition_to_terminate_terminates() {
        let mut machine = halting_machine();

        assert_eq!(
            machine.handle(halting::Event::LocalHalt, &mut ()),
            Some(&Termination::Terminated)
        );
        assert_eq!(trace::take(), ["running handles", "outer handles"]);
        assert_eq!(machine.state(), &halting::State::Running {});
    }
}

#[cfg(feature = "async")]
mod awaitable {
    use futures::executor::block_on;
    use sotu::awaitable::InitializedStateMachine;
    use sotu::prelude::*;

    use crate::common::trace;

    mod halting {
        use sotu::prelude::*;

        use crate::common::trace;

        pub struct Halting;

        pub enum Event {
            Halt,
            Advance,
            LocalHalt,
        }

        #[state_machine(
            initial = State::running(),
            state(derive(Debug, PartialEq)),
            before_transition = Self::before_transition,
            after_transition = Self::after_transition,
            awaitable
        )]
        impl Halting {
            async fn before_transition(&mut self, _source: &State, _target: &State) {
                trace::record("before transition");
            }

            async fn after_transition(&mut self, _source: &State, _target: &State) {
                trace::record("after transition");
            }

            #[state(superstate = outer, entry_action = enter_running, exit_action = exit_running)]
            fn running(event: &Event) -> Outcome<State> {
                trace::record("running handles");

                match event {
                    Event::Halt => Transition(Target::Terminate),
                    Event::Advance => Transition(State::resting().into()),
                    Event::LocalHalt => Super,
                }
            }

            #[superstate(entry_action = enter_outer, exit_action = exit_outer)]
            fn outer(event: &Event) -> Outcome<State> {
                trace::record("outer handles");

                match event {
                    Event::LocalHalt => LocalTransition(Target::Terminate),
                    Event::Halt | Event::Advance => Super,
                }
            }

            #[state(entry_action = enter_resting, exit_action = exit_resting)]
            fn resting() -> Outcome<State> {
                Handled
            }

            #[action]
            fn enter_running() {
                trace::record("enter running");
            }

            #[action]
            fn exit_running() {
                trace::record("exit running");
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
            fn enter_resting() {
                trace::record("enter resting");
            }

            #[action]
            fn exit_resting() {
                trace::record("exit resting");
            }
        }
    }

    /// Return an initialized `Halting` machine in `running`, with an empty
    /// trace.
    fn halting_machine() -> InitializedStateMachine<halting::Halting> {
        let machine = block_on(halting::Halting.uninitialized_state_machine().init(&mut ()));

        trace::take();

        machine
    }

    #[test]
    fn terminate_from_leaf_runs_no_exit_action() {
        let mut machine = halting_machine();

        assert_eq!(
            block_on(machine.handle(halting::Event::Halt, &mut ())),
            Some(&Termination::Terminated)
        );
        assert_eq!(trace::take(), ["running handles"]);
        assert!(machine.is_terminated());
        assert_eq!(machine.termination(), Some(&Termination::Terminated));
        assert_eq!(machine.state(), &halting::State::Running {});
    }

    #[test]
    fn terminated_machine_ignores_events() {
        let mut machine = halting_machine();

        block_on(machine.handle(halting::Event::Halt, &mut ()));
        trace::take();

        assert_eq!(
            block_on(machine.handle(halting::Event::Advance, &mut ())),
            None
        );
        assert!(trace::take().is_empty());
        assert_eq!(machine.state(), &halting::State::Running {});
        assert_eq!(machine.termination(), Some(&Termination::Terminated));
    }

    #[test]
    fn restart_after_terminate_reenters_initial_state() {
        let mut machine = halting_machine();

        block_on(machine.handle(halting::Event::Halt, &mut ()));
        trace::take();

        block_on(machine.restart(&mut ()));

        assert_eq!(trace::take(), ["enter outer", "enter running"]);
        assert_eq!(machine.termination(), None);
        assert!(!machine.is_terminated());
        assert_eq!(machine.state(), &halting::State::Running {});
    }

    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "local transition to the terminate pseudostate")]
    fn local_transition_to_terminate_panics() {
        let mut machine = halting_machine();

        block_on(machine.handle(halting::Event::LocalHalt, &mut ()));
    }

    #[cfg(not(debug_assertions))]
    #[test]
    fn local_transition_to_terminate_terminates() {
        let mut machine = halting_machine();

        assert_eq!(
            block_on(machine.handle(halting::Event::LocalHalt, &mut ())),
            Some(&Termination::Terminated)
        );
        assert_eq!(trace::take(), ["running handles", "outer handles"]);
        assert_eq!(machine.state(), &halting::State::Running {});
    }
}
