//! The machines that need a child with a composite state and history, and a
//! parent with a composite state around a submachine state.
//!
//! A bay runs a pump in its submachine state `DockA`, which is in the composite
//! state `Group`, and a pump in its submachine state `DockB`. Both the bay and
//! the pump have a recovery function.
//!
//! ```plain
//! Bay (recovery)                         Pump (recovery)
//!   Idle                                   initial: history of Region,
//!   Group (shallow history)                         effect "child.initial"
//!     Held (initial)                       Region (shallow history)
//!     DockA: submachine state of Pump        Leaf (initial)
//!   DockB: submachine state of Pump          Side
//!                                        Idle
//! ```
//!
//! The machines have the structure of the hand-written machines of this test
//! crate, and each behavior writes the same name to the context. The macro
//! `docks!` writes the machines of one combination of modes, in the same way as
//! the macro `machines!`.

macro_rules! docks {
    ($($parent:ident)?; $($child:ident)?) => {
        /// A child with a composite state that records shallow history.
        pub(crate) mod pump {
            use sotu::prelude::*;

            use super::signal::Trace;

            /// Makes a leaf defer the event. It carries a number, so that a
            /// test can tell the event from a copy that lost its payload.
            #[derive(Copy, Clone, Eq, PartialEq, Debug)]
            pub(crate) struct Wait(pub(crate) u32);

            /// Makes a leaf go to its sibling.
            #[derive(Copy, Clone, Eq, PartialEq, Debug)]
            pub(crate) struct Step;

            /// Makes a transition in the leaf of a pump, in its composite
            /// state, in a submachine state that runs it and in a composite
            /// state that contains this submachine state.
            #[derive(Copy, Clone, Eq, PartialEq, Debug)]
            pub(crate) struct Conflict;

            /// The events of a pump.
            #[derive(Eq, PartialEq, Debug, Event)]
            pub(crate) enum Input {
                Step(Step),
                Conflict(Conflict),
                Wait(Wait),
            }

            /// The error of a pump.
            #[derive(Copy, Clone, Eq, PartialEq, Debug)]
            pub(crate) enum Fault {
                Exit,
            }

            /// A pump that counts the entries of its leaf and has a recovery
            /// function. The exit behavior of its leaf fails when a flag says
            /// so.
            #[derive(Default, Debug)]
            pub(crate) struct Pump {
                pub(crate) fail_exit: bool,
                pub(crate) entered: u32,
            }

            #[state_machine(
                initial = Target::history(CompositeState::Region).with("child.initial"),
                event = event: Input,
                context = trace: Trace,
                effect = &'static str,
                error = Fault,
                recovery = recover,
                visibility = pub(crate),
                derive(Copy, Clone, Eq, PartialEq, Debug),
            )]
            impl Pump {
                #[composite_state(
                    initial = State::Leaf,
                    history = shallow,
                    entry = region_entry,
                    exit = region_exit,
                )]
                $($child)? fn region(trace: &mut Trace, event: &Input) -> Outcome<Self> {
                    trace.push("region.event");

                    match event {
                        Input::Conflict(_) => {
                            Transition(State::Idle.into()).with("region.conflict")
                        }
                        _ => Unhandled,
                    }
                }

                #[state(parent = region, entry = leaf_entry, exit = leaf_exit)]
                $($child)? fn leaf(trace: &mut Trace, event: &Input) -> Outcome<Self> {
                    trace.push("leaf.event");

                    match event {
                        Input::Step(_) => Transition(State::Side.into()).with("child.step"),
                        Input::Conflict(_) => {
                            Transition(State::Side.into()).with("child.conflict")
                        }
                        Input::Wait(_) => Defer,
                    }
                }

                #[state(parent = region, entry = side_entry, exit = side_exit)]
                $($child)? fn side(trace: &mut Trace) -> Outcome<Self> {
                    trace.push("side.event");

                    Unhandled
                }

                #[state(entry = idle_entry, exit = idle_exit)]
                $($child)? fn idle(trace: &mut Trace) -> Outcome<Self> {
                    trace.push("idle.event");

                    Unhandled
                }

                fn region_entry(trace: &mut Trace) {
                    trace.push("region.entry");
                }

                fn region_exit(trace: &mut Trace) {
                    trace.push("region.exit");
                }

                fn leaf_entry(&mut self, trace: &mut Trace) {
                    trace.push("leaf.entry");
                    self.entered += 1;
                }

                fn leaf_exit(&self, trace: &mut Trace) -> Result<(), Fault> {
                    trace.push("leaf.exit");

                    match self.fail_exit {
                        true => Err(Fault::Exit),
                        false => Ok(()),
                    }
                }

                fn side_entry(trace: &mut Trace) {
                    trace.push("side.entry");
                }

                fn side_exit(trace: &mut Trace) {
                    trace.push("side.exit");
                }

                fn idle_entry(trace: &mut Trace) {
                    trace.push("idle.entry");
                }

                fn idle_exit(trace: &mut Trace) {
                    trace.push("idle.exit");
                }

                #[effect]
                fn apply(trace: &mut Trace, effect: &'static str) {
                    trace.push(effect);
                }

                fn recover(trace: &mut Trace, _fault: &Fault) -> Target<Self> {
                    trace.push("child.recovery");

                    State::Idle.into()
                }
            }
        }

        /// A parent that runs a pump in a submachine state inside a composite
        /// state.
        pub(crate) mod bay {
            use sotu::prelude::*;

            use super::pump::{self, Conflict, Pump, Step, Wait};
            use super::signal::Trace;

            /// The commands of a bay.
            #[derive(Copy, Clone, Eq, PartialEq, Debug)]
            pub(crate) enum Command {
                /// Enters `DockA` with the target of its function.
                EnterA,
                /// Enters `DockB` with the target of its function.
                EnterB,
                /// Leaves `Group`.
                Leave,
                /// Enters the history of `Group`.
                ToGroupHistory,
            }

            /// The events of a bay.
            #[derive(Eq, PartialEq, Debug, Event)]
            pub(crate) enum Input {
                Command(Command),
                Step(Step),
                Conflict(Conflict),
                Wait(Wait),
            }

            /// The error of a bay. It holds the error of a pump.
            #[derive(Copy, Clone, Eq, PartialEq, Debug)]
            pub(crate) enum Error {
                Pump(pump::Fault),
            }

            impl From<pump::Fault> for Error {
                fn from(fault: pump::Fault) -> Self {
                    Self::Pump(fault)
                }
            }

            /// A bay that owns one pump for each of its submachine states and
            /// has a recovery function.
            #[derive(Default, Debug)]
            pub(crate) struct Bay {
                pub(crate) dock_a: sotu::Submachine<Pump>,
                pub(crate) dock_b: sotu::Submachine<Pump>,
                /// The error that the recovery function received last.
                pub(crate) seen: Option<Error>,
            }

            #[state_machine(
                initial = State::Idle,
                event = event: Input,
                context = trace: Trace,
                effect = &'static str,
                error = Error,
                recovery = recover,
                visibility = pub(crate),
                derive(Clone, Eq, PartialEq, Debug),
            )]
            impl Bay {
                #[state(entry = idle_entry, exit = idle_exit)]
                $($parent)? fn idle(trace: &mut Trace, event: &Input) -> Outcome<Self> {
                    trace.push("idle.event");

                    match event {
                        Input::Command(Command::EnterA) => {
                            Transition(State::dock_a()).with("entry_a")
                        }
                        Input::Command(Command::ToGroupHistory) => {
                            Transition(Target::history(CompositeState::Group)).with("to_group")
                        }
                        _ => Unhandled,
                    }
                }

                #[composite_state(
                    initial = State::Held,
                    history = shallow,
                    entry = group_entry,
                    exit = group_exit,
                )]
                $($parent)? fn group(trace: &mut Trace, event: &Input) -> Outcome<Self> {
                    trace.push("group.event");

                    match event {
                        Input::Command(Command::Leave) => {
                            Transition(State::Idle.into()).with("leave")
                        }
                        Input::Conflict(_) => {
                            Transition(State::Idle.into()).with("group.conflict")
                        }
                        Input::Step(_) => Handled,
                        _ => Unhandled,
                    }
                }

                #[state(parent = group)]
                fn held() -> Outcome<Self> {
                    Unhandled
                }

                #[submachine_state(
                    machine = Pump,
                    field = dock_a,
                    parent = group,
                    entry = dock_a_entry,
                    exit = dock_a_exit,
                )]
                $($parent)? fn dock_a(trace: &mut Trace, event: &Input) -> Outcome<Self> {
                    trace.push("a.event");

                    match event {
                        Input::Command(Command::EnterB) => {
                            Transition(State::dock_b()).with("to_b")
                        }
                        Input::Conflict(_) => {
                            Transition(State::Idle.into()).with("a.conflict")
                        }
                        _ => Unhandled,
                    }
                }

                #[submachine_state(
                    machine = Pump,
                    field = dock_b,
                    entry = dock_b_entry,
                    exit = dock_b_exit,
                )]
                $($parent)? fn dock_b(trace: &mut Trace, event: &Input) -> Outcome<Self> {
                    trace.push("b.event");

                    match event {
                        Input::Command(Command::EnterA) => {
                            Transition(State::dock_a()).with("to_a")
                        }
                        _ => Unhandled,
                    }
                }

                fn idle_entry(trace: &mut Trace) {
                    trace.push("idle.entry");
                }

                fn idle_exit(trace: &mut Trace) {
                    trace.push("idle.exit");
                }

                fn group_entry(trace: &mut Trace) {
                    trace.push("group.entry");
                }

                fn group_exit(trace: &mut Trace) {
                    trace.push("group.exit");
                }

                fn dock_a_entry(trace: &mut Trace) {
                    trace.push("a.entry");
                }

                fn dock_a_exit(trace: &mut Trace) {
                    trace.push("a.exit");
                }

                fn dock_b_entry(trace: &mut Trace) {
                    trace.push("b.entry");
                }

                fn dock_b_exit(trace: &mut Trace) {
                    trace.push("b.exit");
                }

                #[effect]
                fn apply(trace: &mut Trace, effect: &'static str) {
                    trace.push(effect);
                }

                fn recover(&mut self, trace: &mut Trace, error: &Error) -> Target<Self> {
                    trace.push("parent.recovery");
                    self.seen = Some(*error);

                    State::Idle.into()
                }
            }
        }
    };
}
