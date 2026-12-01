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
            fn running(event: &Event) -> Outcome<Self> {
                trace::record("running handles");

                match event {
                    Event::Halt => Transition(Target::Terminate, ()),
                    Event::Advance => Transition(State::resting().into(), ()),
                    Event::LocalHalt => Super,
                }
            }

            #[superstate(entry_action = enter_outer, exit_action = exit_outer)]
            fn outer(event: &Event) -> Outcome<Self> {
                trace::record("outer handles");

                match event {
                    Event::LocalHalt => LocalTransition(Target::Terminate, ()),
                    Event::Halt | Event::Advance => Super,
                }
            }

            #[state(entry_action = enter_resting, exit_action = exit_resting)]
            fn resting() -> Outcome<Self> {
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

    mod gear {
        use sotu::prelude::*;

        use crate::common::trace;

        /// The innermost machine, which can terminate the whole hierarchy or
        /// leave through either of its exit points.
        pub struct Gear;

        impl Default for Gear {
            fn default() -> Self {
                trace::record("gear created");

                Self
            }
        }

        impl Drop for Gear {
            fn drop(&mut self) {
                trace::record("gear dropped");
            }
        }

        pub struct Halt;

        pub struct Slip;

        pub struct Jam;

        #[derive(Event)]
        pub enum Event {
            Halt(Halt),
            Slip(Slip),
            Jam(Jam),
        }

        pub enum GearExit {
            Slipped,
            Jammed,
        }

        #[state_machine(
            initial = State::turning(),
            exit_point = GearExit,
            state(derive(Debug, PartialEq))
        )]
        impl Gear {
            #[state(exit_action = exit_turning)]
            fn turning(event: &Event) -> Outcome<Self> {
                match event {
                    Event::Halt(_) => Transition(Target::Terminate, ()),
                    Event::Slip(_) => Transition(Target::ExitPoint(GearExit::Slipped), ()),
                    Event::Jam(_) => Transition(Target::ExitPoint(GearExit::Jammed), ()),
                }
            }

            #[action]
            fn exit_turning() {
                trace::record("exit turning");
            }
        }
    }

    mod gearbox {
        use sotu::prelude::*;

        use super::gear;
        use crate::common::trace;

        /// The middle machine, which mounts the gear and answers its exit
        /// points.
        pub struct Gearbox {
            pub gear: Option<gear::Gear>,
        }

        impl Default for Gearbox {
            fn default() -> Self {
                trace::record("gearbox created");

                Self { gear: None }
            }
        }

        impl Drop for Gearbox {
            fn drop(&mut self) {
                trace::record("gearbox dropped");
            }
        }

        #[derive(Event)]
        pub enum Event {
            Halt(gear::Halt),
            Slip(gear::Slip),
            Jam(gear::Jam),
        }

        pub enum GearboxExit {
            Stalled,
        }

        #[state_machine(
            initial = Superstate::engaged(),
            exit_point = GearboxExit,
            state(derive(Debug, PartialEq))
        )]
        impl Gearbox {
            #[submachine(
                machine = gear::Gear,
                field = gear,
                exit_point_handler = gear_exited,
                exit_action = exit_engaged
            )]
            fn engaged(event: &Event) -> Outcome<Self> {
                match event {
                    Event::Halt(_) | Event::Slip(_) | Event::Jam(_) => Super,
                }
            }

            #[exit_point_handler]
            fn gear_exited(exit_point: gear::GearExit) -> Outcome<Self> {
                trace::record("gear exit point handler");

                match exit_point {
                    gear::GearExit::Slipped => {
                        Transition(Target::ExitPoint(GearboxExit::Stalled), ())
                    }
                    gear::GearExit::Jammed => Transition(Target::Terminate, ()),
                }
            }

            #[action]
            fn exit_engaged() {
                trace::record("exit engaged");
            }
        }
    }

    mod drive {
        use sotu::prelude::*;

        use super::{gear, gearbox};
        use crate::common::trace;

        /// The root machine, which mounts the gearbox.
        pub struct Drive {
            pub gearbox: Option<gearbox::Gearbox>,
        }

        #[derive(Event)]
        pub enum Event {
            Halt(gear::Halt),
            Slip(gear::Slip),
            Jam(gear::Jam),
        }

        #[state_machine(
            initial = Superstate::running(),
            state(derive(Debug, PartialEq)),
            before_transition = Self::before_transition,
            after_transition = Self::after_transition
        )]
        impl Drive {
            fn before_transition(&mut self, _source: &State, _target: &State) {
                trace::record("before transition");
            }

            fn after_transition(&mut self, _source: &State, _target: &State) {
                trace::record("after transition");
            }

            #[submachine(
                machine = gearbox::Gearbox,
                field = gearbox,
                exit_point_handler = gearbox_exited,
                exit_action = exit_running
            )]
            fn running(event: &Event) -> Outcome<Self> {
                match event {
                    Event::Halt(_) | Event::Slip(_) | Event::Jam(_) => Super,
                }
            }

            #[exit_point_handler]
            fn gearbox_exited(exit_point: gearbox::GearboxExit) -> Outcome<Self> {
                trace::record("gearbox exit point handler");

                match exit_point {
                    gearbox::GearboxExit::Stalled => Transition(State::parked().into(), ()),
                }
            }

            #[state]
            fn parked() -> Outcome<Self> {
                Handled
            }

            #[action]
            fn exit_running() {
                trace::record("exit running");
            }
        }
    }

    /// Return an initialized `Drive` machine with the gearbox and the gear
    /// mounted, after checking both were created outermost first.
    fn drive_machine() -> InitializedStateMachine<drive::Drive> {
        let machine = drive::Drive { gearbox: None }
            .uninitialized_state_machine()
            .init(&mut ());

        assert_eq!(trace::take(), ["gearbox created", "gear created"]);

        machine
    }

    #[test]
    fn terminate_inside_nested_mount_drops_instances_innermost_first() {
        let mut machine = drive_machine();

        assert_eq!(
            machine.handle(gear::Halt, &mut ()),
            Some(&Termination::Terminated)
        );
        assert_eq!(trace::take(), ["gear dropped", "gearbox dropped"]);
        assert!(machine.gearbox.is_none());
        assert!(machine.is_terminated());
        assert_eq!(
            machine.state(),
            &drive::State::Running(gearbox::State::Engaged(gear::State::Turning {}))
        );
    }

    #[test]
    fn exit_point_handler_terminate_drops_instances_innermost_first() {
        let mut machine = drive_machine();

        assert_eq!(
            machine.handle(gear::Jam, &mut ()),
            Some(&Termination::Terminated)
        );
        assert_eq!(
            trace::take(),
            [
                "gear exit point handler",
                "exit turning",
                "gear dropped",
                "gearbox dropped"
            ]
        );
        assert!(machine.gearbox.is_none());
        assert_eq!(
            machine.state(),
            &drive::State::Running(gearbox::State::Engaged(gear::State::Turning {}))
        );
    }
}

#[cfg(feature = "async")]
mod awaitable {
    use futures::executor::block_on;
    use sotu::awaitable::InitializedStateMachine;
    use sotu::prelude::*;

    use crate::common::interrupt::poll_then_drop;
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
            fn running(event: &Event) -> Outcome<Self> {
                trace::record("running handles");

                match event {
                    Event::Halt => Transition(Target::Terminate, ()),
                    Event::Advance => Transition(State::resting().into(), ()),
                    Event::LocalHalt => Super,
                }
            }

            #[superstate(entry_action = enter_outer, exit_action = exit_outer)]
            fn outer(event: &Event) -> Outcome<Self> {
                trace::record("outer handles");

                match event {
                    Event::LocalHalt => LocalTransition(Target::Terminate, ()),
                    Event::Halt | Event::Advance => Super,
                }
            }

            #[state(entry_action = enter_resting, exit_action = exit_resting)]
            fn resting() -> Outcome<Self> {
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

    mod gear {
        use sotu::prelude::*;

        use crate::common::pending_once::pending_once;
        use crate::common::trace;

        /// The innermost machine, which can terminate the whole hierarchy or
        /// leave through either of its exit points.
        pub struct Gear;

        impl Default for Gear {
            fn default() -> Self {
                trace::record("gear created");

                Self
            }
        }

        impl Drop for Gear {
            fn drop(&mut self) {
                trace::record("gear dropped");
            }
        }

        pub struct Halt;

        pub struct Slip;

        pub struct Jam;

        #[derive(Event)]
        pub enum Event {
            Halt(Halt),
            Slip(Slip),
            Jam(Jam),
        }

        pub enum GearExit {
            Slipped,
            Jammed,
        }

        #[state_machine(
            initial = State::turning(),
            exit_point = GearExit,
            state(derive(Debug, PartialEq)),
            awaitable
        )]
        impl Gear {
            #[state(exit_action = exit_turning)]
            fn turning(event: &Event) -> Outcome<Self> {
                match event {
                    Event::Halt(_) => Transition(Target::Terminate, ()),
                    Event::Slip(_) => Transition(Target::ExitPoint(GearExit::Slipped), ()),
                    Event::Jam(_) => Transition(Target::ExitPoint(GearExit::Jammed), ()),
                }
            }

            #[action]
            async fn exit_turning() {
                pending_once().await;
                trace::record("exit turning");
            }
        }
    }

    mod gearbox {
        use sotu::prelude::*;

        use super::gear;
        use crate::common::pending_once::pending_once;
        use crate::common::trace;

        /// The middle machine, which mounts the gear and answers its exit
        /// points.
        pub struct Gearbox {
            pub gear: Option<gear::Gear>,
        }

        impl Default for Gearbox {
            fn default() -> Self {
                trace::record("gearbox created");

                Self { gear: None }
            }
        }

        impl Drop for Gearbox {
            fn drop(&mut self) {
                trace::record("gearbox dropped");
            }
        }

        #[derive(Event)]
        pub enum Event {
            Halt(gear::Halt),
            Slip(gear::Slip),
            Jam(gear::Jam),
        }

        pub enum GearboxExit {
            Stalled,
        }

        #[state_machine(
            initial = Superstate::engaged(),
            exit_point = GearboxExit,
            state(derive(Debug, PartialEq)),
            awaitable
        )]
        impl Gearbox {
            #[submachine(
                machine = gear::Gear,
                field = gear,
                exit_point_handler = gear_exited,
                exit_action = exit_engaged
            )]
            fn engaged(event: &Event) -> Outcome<Self> {
                match event {
                    Event::Halt(_) | Event::Slip(_) | Event::Jam(_) => Super,
                }
            }

            #[exit_point_handler]
            fn gear_exited(exit_point: gear::GearExit) -> Outcome<Self> {
                trace::record("gear exit point handler");

                match exit_point {
                    gear::GearExit::Slipped => {
                        Transition(Target::ExitPoint(GearboxExit::Stalled), ())
                    }
                    gear::GearExit::Jammed => Transition(Target::Terminate, ()),
                }
            }

            #[action]
            async fn exit_engaged() {
                pending_once().await;
                trace::record("exit engaged");
            }
        }
    }

    mod drive {
        use sotu::prelude::*;

        use super::{gear, gearbox};
        use crate::common::pending_once::pending_once;
        use crate::common::trace;

        /// The root machine, which mounts the gearbox.
        pub struct Drive {
            pub gearbox: Option<gearbox::Gearbox>,
        }

        #[derive(Event)]
        pub enum Event {
            Halt(gear::Halt),
            Slip(gear::Slip),
            Jam(gear::Jam),
        }

        #[state_machine(
            initial = Superstate::running(),
            state(derive(Debug, PartialEq)),
            before_transition = Self::before_transition,
            after_transition = Self::after_transition,
            awaitable
        )]
        impl Drive {
            async fn before_transition(&mut self, _source: &State, _target: &State) {
                pending_once().await;
                trace::record("before transition");
            }

            async fn after_transition(&mut self, _source: &State, _target: &State) {
                pending_once().await;
                trace::record("after transition");
            }

            #[submachine(
                machine = gearbox::Gearbox,
                field = gearbox,
                exit_point_handler = gearbox_exited,
                exit_action = exit_running
            )]
            fn running(event: &Event) -> Outcome<Self> {
                match event {
                    Event::Halt(_) | Event::Slip(_) | Event::Jam(_) => Super,
                }
            }

            #[exit_point_handler]
            fn gearbox_exited(exit_point: gearbox::GearboxExit) -> Outcome<Self> {
                trace::record("gearbox exit point handler");

                match exit_point {
                    gearbox::GearboxExit::Stalled => Transition(State::parked().into(), ()),
                }
            }

            #[state]
            fn parked() -> Outcome<Self> {
                Handled
            }

            #[action]
            async fn exit_running() {
                pending_once().await;
                trace::record("exit running");
            }
        }
    }

    /// Return an initialized `Drive` machine with the gearbox and the gear
    /// mounted, after checking both were created outermost first.
    fn drive_machine() -> InitializedStateMachine<drive::Drive> {
        let machine = block_on(
            drive::Drive { gearbox: None }
                .uninitialized_state_machine()
                .init(&mut ()),
        );

        assert_eq!(trace::take(), ["gearbox created", "gear created"]);

        machine
    }

    #[test]
    fn terminate_inside_nested_mount_completes_on_first_poll() {
        let mut machine = drive_machine();

        assert!(poll_then_drop(machine.handle(gear::Halt, &mut ()), 1));
        assert_eq!(trace::take(), ["gear dropped", "gearbox dropped"]);
        assert!(machine.gearbox.is_none());
        assert_eq!(machine.termination(), Some(&Termination::Terminated));
        assert_eq!(
            machine.state(),
            &drive::State::Running(gearbox::State::Engaged(gear::State::Turning {}))
        );
    }

    #[test]
    fn exit_point_handler_terminate_drops_instances_innermost_first() {
        let mut machine = drive_machine();

        assert_eq!(
            block_on(machine.handle(gear::Jam, &mut ())),
            Some(&Termination::Terminated)
        );
        assert_eq!(
            trace::take(),
            [
                "gear exit point handler",
                "exit turning",
                "gear dropped",
                "gearbox dropped"
            ]
        );
        assert!(machine.gearbox.is_none());
    }

    #[test]
    fn interrupted_exit_before_terminate_resumes() {
        let mut machine = drive_machine();

        assert!(!poll_then_drop(machine.handle(gear::Jam, &mut ()), 1));
        assert_eq!(trace::take(), ["gear exit point handler"]);
        assert_eq!(machine.termination(), None);

        assert_eq!(block_on(machine.handle(gear::Halt, &mut ())), None);
        assert_eq!(
            trace::take(),
            ["exit turning", "gear dropped", "gearbox dropped"]
        );
        assert_eq!(machine.termination(), Some(&Termination::Terminated));
    }
}
