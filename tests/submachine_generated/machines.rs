//! The machines of the suite, written with the attributes of the crate.
//!
//! A washer runs a door in its submachine state `Loading`.
//!
//! ```plain
//! Washer              Door
//!   Idle                Closed (initial)
//!   Loading: Door       Opened
//! ```
//!
//! Every behavior writes its name to the context, so each test compares the
//! complete trace of a step. The macro `machines!` writes the machines of one
//! combination of modes. A function of a parent or of a child is `async` if the
//! tokens before the semicolon or after it are `async`, so that one source
//! gives each combination of a blocking or awaitable parent with a blocking or
//! awaitable child.

macro_rules! machines {
    ($($parent:ident)?; $($child:ident)?) => {
        /// The events that the machines carry and the trace that they write.
        pub(crate) mod signal {
            /// The trace of a step. It is also the context of the machines.
            pub(crate) type Trace = Vec<&'static str>;

            /// Opens a door.
            #[derive(Copy, Clone, Eq, PartialEq, Debug)]
            pub(crate) struct Open;

            /// Closes a door.
            #[derive(Copy, Clone, Eq, PartialEq, Debug)]
            pub(crate) struct Close;

            /// Seals a door, so that it reaches its final state.
            #[derive(Copy, Clone, Eq, PartialEq, Debug)]
            pub(crate) struct Seal;

            /// The events of the washer that no child handles.
            #[derive(Copy, Clone, Eq, PartialEq, Debug)]
            pub(crate) enum Command {
                /// Enters `Loading` with a target that names a leaf of the
                /// door.
                Load,
                /// Enters `Loading` with the target of its function.
                Fill,
                /// Leaves a submachine state.
                Stop,
                /// Is handled by the handler of a submachine state.
                Rinse,
            }
        }

        /// A child.
        pub(crate) mod door {
            use sotu::prelude::*;

            use super::signal::{Close, Open, Seal, Trace};

            /// The events of a door.
            #[derive(Eq, PartialEq, Debug, Event)]
            pub(crate) enum Input {
                Open(Open),
                Close(Close),
                Seal(Seal),
            }

            /// A door.
            #[derive(Default, Debug)]
            pub(crate) struct Door;

            #[state_machine(
                initial = State::Closed,
                event = event: Input,
                context = trace: Trace,
                effect = &'static str,
                visibility = pub(crate),
                derive(Copy, Clone, Eq, PartialEq, Debug),
            )]
            impl Door {
                #[state(entry = closed_entry, exit = closed_exit)]
                $($child)? fn closed(trace: &mut Trace, event: &Input) -> Outcome<Self> {
                    trace.push("closed.event");

                    match event {
                        Input::Open(_) => Transition(State::Opened.into()).with("open"),
                        Input::Seal(_) => Transition(State::Sealed.into()).with("seal"),
                        Input::Close(_) => Unhandled,
                    }
                }

                #[state(entry = opened_entry, exit = opened_exit)]
                fn opened(trace: &mut Trace, event: &Input) -> Outcome<Self> {
                    trace.push("opened.event");

                    match event {
                        Input::Close(_) => Transition(State::Closed.into()).with("close"),
                        Input::Open(_) | Input::Seal(_) => Unhandled,
                    }
                }

                #[final_state]
                fn sealed() {}

                fn closed_entry(trace: &mut Trace) {
                    trace.push("closed.entry");
                }

                fn closed_exit(trace: &mut Trace) {
                    trace.push("closed.exit");
                }

                fn opened_entry(trace: &mut Trace) {
                    trace.push("opened.entry");
                }

                fn opened_exit(trace: &mut Trace) {
                    trace.push("opened.exit");
                }

                #[effect]
                fn apply(trace: &mut Trace, effect: &'static str) {
                    trace.push(effect);
                }
            }
        }

        /// A parent that runs a door in `Loading`.
        pub(crate) mod washer {
            use sotu::prelude::*;

            use super::door::{self, Door};
            use super::signal::{Close, Command, Open, Seal, Trace};

            /// The events of the washer: its own commands and each event of
            /// the door.
            #[derive(Eq, PartialEq, Debug, Event)]
            pub(crate) enum Input {
                Command(Command),
                Open(Open),
                Close(Close),
                Seal(Seal),
            }

            /// A washer that owns one child for each submachine state.
            #[derive(Default, Debug)]
            pub(crate) struct Washer {
                pub(crate) door: Door,
            }

            #[state_machine(
                initial = State::Idle,
                event = event: Input,
                context = trace: Trace,
                effect = &'static str,
                visibility = pub(crate),
                derive(Clone, Eq, PartialEq, Debug),
            )]
            impl Washer {
                #[state(entry = idle_entry, exit = idle_exit)]
                $($parent)? fn idle(trace: &mut Trace, event: &Input) -> Outcome<Self> {
                    trace.push("idle.event");

                    match event {
                        Input::Command(Command::Load) => {
                            Transition(State::Loading(door::State::Opened).into()).with("load")
                        }
                        Input::Command(Command::Fill) => Transition(State::loading()).with("fill"),
                        _ => Unhandled,
                    }
                }

                #[submachine_state(
                    machine = Door,
                    field = door,
                    entry = loading_entry,
                    exit = loading_exit,
                    completion = loading_completion,
                )]
                fn loading(trace: &mut Trace, event: &Input) -> Outcome<Self> {
                    trace.push("loading.event");

                    match event {
                        Input::Command(Command::Rinse) => Handled,
                        Input::Command(Command::Stop) => Transition(State::Idle.into()).with("stop"),
                        _ => Unhandled,
                    }
                }

                fn idle_entry(trace: &mut Trace) {
                    trace.push("idle.entry");
                }

                fn idle_exit(trace: &mut Trace) {
                    trace.push("idle.exit");
                }

                fn loading_entry(trace: &mut Trace) {
                    trace.push("loading.entry");
                }

                fn loading_exit(trace: &mut Trace) {
                    trace.push("loading.exit");
                }

                fn loading_completion(trace: &mut Trace) -> Outcome<Self> {
                    trace.push("loading.completion");

                    Transition(State::Idle.into()).with("loading.completed")
                }

                #[effect]
                fn apply(trace: &mut Trace, effect: &'static str) {
                    trace.push(effect);
                }
            }
        }
    };
}
