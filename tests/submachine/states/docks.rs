//! The machines that need a child with a composite state and history, and a
//! parent with a composite state around a submachine state.
//!
//! A bay runs a pump in its submachine state `DockA`, which is in the composite
//! state `Group`, and a pump in its submachine state `DockB`. Both the bay and
//! the pump have a recovery function. A yard runs a bay in its submachine state
//! `Inside`, so that a test reaches the pumps through two levels.
//!
//! ```plain
//! Bay (recovery)                         Pump (recovery)
//!   Idle                                   initial: history of Region,
//!   Group (shallow history)                         effect "child.initial"
//!     Held (initial)                       Region (shallow history)
//!     DockA: submachine state of Pump        Leaf (initial)
//!   DockB: submachine state of Pump          Side
//!                                        Idle
//!
//! Yard
//!   Outside (initial)
//!   Inside: submachine state of Bay
//! ```
//!
//! The machines have the structure of the hand-written machines of this test
//! crate, and each behavior writes the same name to the context. The macro
//! `docks!` writes the machines of one combination of modes, in the same way as
//! the macro `machines!`.
//!
//! Each function of an awaitable bay or pump writes its name and then suspends
//! once, so that a test can drop a step inside each behavior. `Leaf` and `Side`
//! have a completion function that writes nothing and selects no transition. A
//! step that enters one of them therefore ends in a behavior of the child.

/// Suspends the function that calls it once, if the token is `async`.
macro_rules! suspend_if_async {
    () => {};
    (async) => {
        crate::pending::suspend().await
    };
}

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
                    suspend_if_async!($($child)?);

                    match event {
                        Input::Conflict(_) => {
                            Transition(State::Idle.into()).with("region.conflict")
                        }
                        _ => Unhandled,
                    }
                }

                #[state(
                    parent = region,
                    entry = leaf_entry,
                    exit = leaf_exit,
                    completion = leaf_completion,
                )]
                $($child)? fn leaf(trace: &mut Trace, event: &Input) -> Outcome<Self> {
                    trace.push("leaf.event");
                    suspend_if_async!($($child)?);

                    match event {
                        Input::Step(_) => Transition(State::Side.into()).with("child.step"),
                        Input::Conflict(_) => {
                            Transition(State::Side.into()).with("child.conflict")
                        }
                        Input::Wait(_) => Defer,
                    }
                }

                #[state(
                    parent = region,
                    entry = side_entry,
                    exit = side_exit,
                    completion = side_completion,
                )]
                $($child)? fn side(trace: &mut Trace) -> Outcome<Self> {
                    trace.push("side.event");
                    suspend_if_async!($($child)?);

                    Unhandled
                }

                #[state(entry = idle_entry, exit = idle_exit)]
                $($child)? fn idle(trace: &mut Trace) -> Outcome<Self> {
                    trace.push("idle.event");
                    suspend_if_async!($($child)?);

                    Unhandled
                }

                $($child)? fn region_entry(trace: &mut Trace) {
                    trace.push("region.entry");
                    suspend_if_async!($($child)?);
                }

                $($child)? fn region_exit(trace: &mut Trace) {
                    trace.push("region.exit");
                    suspend_if_async!($($child)?);
                }

                $($child)? fn leaf_entry(&mut self, trace: &mut Trace) {
                    trace.push("leaf.entry");
                    suspend_if_async!($($child)?);
                    self.entered += 1;
                }

                $($child)? fn leaf_exit(&self, trace: &mut Trace) -> Result<(), Fault> {
                    trace.push("leaf.exit");
                    suspend_if_async!($($child)?);

                    match self.fail_exit {
                        true => Err(Fault::Exit),
                        false => Ok(()),
                    }
                }

                $($child)? fn leaf_completion() -> Outcome<Self> {
                    suspend_if_async!($($child)?);

                    Unhandled
                }

                $($child)? fn side_entry(trace: &mut Trace) {
                    trace.push("side.entry");
                    suspend_if_async!($($child)?);
                }

                $($child)? fn side_exit(trace: &mut Trace) {
                    trace.push("side.exit");
                    suspend_if_async!($($child)?);
                }

                $($child)? fn side_completion() -> Outcome<Self> {
                    suspend_if_async!($($child)?);

                    Unhandled
                }

                $($child)? fn idle_entry(trace: &mut Trace) {
                    trace.push("idle.entry");
                    suspend_if_async!($($child)?);
                }

                $($child)? fn idle_exit(trace: &mut Trace) {
                    trace.push("idle.exit");
                    suspend_if_async!($($child)?);
                }

                #[effect]
                $($child)? fn apply(trace: &mut Trace, effect: &'static str) {
                    trace.push(effect);
                    suspend_if_async!($($child)?);
                }

                $($child)? fn recover(trace: &mut Trace, _fault: &Fault) -> Target<Self> {
                    trace.push("child.recovery");
                    suspend_if_async!($($child)?);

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
                    suspend_if_async!($($parent)?);

                    match event {
                        Input::Command(Command::EnterA) => {
                            Transition(State::dock_a()).with("entry_a")
                        }
                        Input::Command(Command::EnterB) => {
                            Transition(State::dock_b()).with("entry_b")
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
                    suspend_if_async!($($parent)?);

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
                $($parent)? fn held() -> Outcome<Self> {
                    suspend_if_async!($($parent)?);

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
                    suspend_if_async!($($parent)?);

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
                    suspend_if_async!($($parent)?);

                    match event {
                        Input::Command(Command::EnterA) => {
                            Transition(State::dock_a()).with("to_a")
                        }
                        _ => Unhandled,
                    }
                }

                $($parent)? fn idle_entry(trace: &mut Trace) {
                    trace.push("idle.entry");
                    suspend_if_async!($($parent)?);
                }

                $($parent)? fn idle_exit(trace: &mut Trace) {
                    trace.push("idle.exit");
                    suspend_if_async!($($parent)?);
                }

                $($parent)? fn group_entry(trace: &mut Trace) {
                    trace.push("group.entry");
                    suspend_if_async!($($parent)?);
                }

                $($parent)? fn group_exit(trace: &mut Trace) {
                    trace.push("group.exit");
                    suspend_if_async!($($parent)?);
                }

                $($parent)? fn dock_a_entry(trace: &mut Trace) {
                    trace.push("a.entry");
                    suspend_if_async!($($parent)?);
                }

                $($parent)? fn dock_a_exit(trace: &mut Trace) {
                    trace.push("a.exit");
                    suspend_if_async!($($parent)?);
                }

                $($parent)? fn dock_b_entry(trace: &mut Trace) {
                    trace.push("b.entry");
                    suspend_if_async!($($parent)?);
                }

                $($parent)? fn dock_b_exit(trace: &mut Trace) {
                    trace.push("b.exit");
                    suspend_if_async!($($parent)?);
                }

                #[effect]
                $($parent)? fn apply(trace: &mut Trace, effect: &'static str) {
                    trace.push(effect);
                    suspend_if_async!($($parent)?);
                }

                $($parent)? fn recover(
                    &mut self,
                    trace: &mut Trace,
                    error: &Error,
                ) -> Target<Self> {
                    trace.push("parent.recovery");
                    suspend_if_async!($($parent)?);
                    self.seen = Some(*error);

                    State::Idle.into()
                }
            }
        }

        /// A parent that runs a bay in its submachine state, so that the pumps
        /// of the bay are two levels below it.
        pub(crate) mod yard {
            use sotu::prelude::*;

            use super::bay::{self, Bay};
            use super::pump::{Conflict, Step, Wait};
            use super::signal::Trace;

            /// Enters and leaves the bay of a yard.
            #[derive(Copy, Clone, Eq, PartialEq, Debug)]
            pub(crate) enum Gate {
                Enter,
                Leave,
            }

            /// The events of a yard: its own commands and each event of the bay.
            #[derive(Eq, PartialEq, Debug, Event)]
            pub(crate) enum Input {
                Gate(Gate),
                Command(bay::Command),
                Step(Step),
                Conflict(Conflict),
                Wait(Wait),
            }

            /// A yard that owns one bay.
            #[derive(Default, Debug)]
            pub(crate) struct Yard {
                pub(crate) bay: sotu::Submachine<Bay>,
            }

            #[state_machine(
                initial = State::Outside,
                event = event: Input,
                context = trace: Trace,
                error = bay::Error,
                visibility = pub(crate),
                derive(Clone, Eq, PartialEq, Debug),
            )]
            impl Yard {
                #[state(entry = outside_entry)]
                $($parent)? fn outside(event: &Input) -> Outcome<Self> {
                    match event {
                        Input::Gate(Gate::Enter) => Transition(State::inside()),
                        _ => Unhandled,
                    }
                }

                #[submachine_state(machine = Bay, field = bay)]
                fn inside(event: &Input) -> Outcome<Self> {
                    match event {
                        Input::Gate(Gate::Leave) => Transition(State::Outside.into()),
                        _ => Unhandled,
                    }
                }

                fn outside_entry(trace: &mut Trace) {
                    trace.push("outside.entry");
                }
            }
        }
    };
}
