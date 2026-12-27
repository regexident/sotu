//! The machines of the history around a submachine state.
//!
//! A pier runs a gate in its submachine state `Slip`, which is inside `Jetty`.
//! `Jetty` is inside `Mole`, and `Mole` records deep history. The continuation
//! of `Slip` maps the exit point `Out` of the gate to `Landing`, which is
//! outside both composite states.
//!
//! ```plain
//! Pier                                   Gate
//!   Landing                                Open (initial)
//!   Mole (deep history)                      Go: exit point Out
//!     Post (initial)                         Branch: goes to the choice Pick
//!                                          Pick: a choice that returns the
//!                                            exit point Out
//!     Jetty
//!       Pontoon (initial)
//!       Slip: submachine state of Gate
//! ```
//!
//! The macro `pier!` writes the machines of one combination of modes, as the
//! macro `washer!` does.

macro_rules! pier {
    ($($parent:ident)?; $($child:ident)?) => {
        /// A child with an exit point that a handler and a choice reach.
        pub(crate) mod gate {
            use sotu::prelude::*;

            use crate::signal::{Branch, Go, Trace};

            /// The events of a gate.
            #[derive(Eq, PartialEq, Debug, Event)]
            pub(crate) enum Input {
                Go(Go),
                Branch(Branch),
            }

            /// The exit points of a gate.
            #[derive(Copy, Clone, Eq, PartialEq, Debug)]
            pub(crate) enum Exit {
                Out,
            }

            /// The error of a gate.
            #[derive(Copy, Clone, Eq, PartialEq, Debug)]
            pub(crate) struct Fault;

            /// A gate.
            #[derive(Default, Debug)]
            pub(crate) struct Gate;

            #[state_machine(
                initial = State::Open,
                event = event: Input,
                context = trace: Trace,
                effect = &'static str,
                error = Fault,
                exit_point = Exit,
                visibility = pub(crate),
                derive(Copy, Clone, Eq, PartialEq, Debug),
            )]
            impl Gate {
                #[state(entry = open_entry, exit = open_exit)]
                $($child)? fn open(trace: &mut Trace, event: &Input) -> Outcome<Self> {
                    trace.push("open.event");

                    match event {
                        Input::Go(_) => Transition(Target::exit(Exit::Out).with("gate.go")),
                        Input::Branch(_) => Transition(Choice::Pick.into()),
                    }
                }

                #[choice]
                $($child)? fn pick(trace: &mut Trace) -> Result<Target<Self>, Fault> {
                    trace.push("gate.choice");

                    Ok(Target::exit(Exit::Out).with("gate.picked"))
                }

                fn open_entry(trace: &mut Trace) {
                    trace.push("open.entry");
                }

                fn open_exit(trace: &mut Trace) {
                    trace.push("open.exit");
                }

                #[effect]
                fn apply(trace: &mut Trace, effect: &'static str) {
                    trace.push(effect);
                }
            }
        }

        /// A parent with a submachine state in composite states with deep
        /// history.
        pub(crate) mod pier {
            use sotu::prelude::*;

            use super::gate::{self, Gate};
            use crate::signal::{Berthing, Branch, Go, Trace};

            /// The events of the pier: its own orders and the events of the
            /// gate.
            #[derive(Eq, PartialEq, Debug, Event)]
            pub(crate) enum Input {
                Berthing(Berthing),
                Go(Go),
                Branch(Branch),
            }

            /// The error of the pier. It holds the error of the gate.
            #[derive(Copy, Clone, Eq, PartialEq, Debug)]
            pub(crate) enum Error {
                Gate(gate::Fault),
            }

            impl From<gate::Fault> for Error {
                fn from(fault: gate::Fault) -> Self {
                    Self::Gate(fault)
                }
            }

            /// A pier that owns the gate of its submachine state.
            #[derive(Default, Debug)]
            pub(crate) struct Pier {
                pub(crate) slip: sotu::Submachine<Gate>,
            }

            #[state_machine(
                initial = State::Landing,
                event = event: Input,
                context = trace: Trace,
                effect = &'static str,
                error = Error,
                visibility = pub(crate),
                derive(Clone, Eq, PartialEq, Debug),
            )]
            impl Pier {
                #[state]
                $($parent)? fn landing(trace: &mut Trace, event: &Input) -> Outcome<Self> {
                    trace.push("landing.event");

                    match event {
                        Input::Berthing(Berthing::Slip) => {
                            Transition(State::slip()).with("to_slip")
                        }
                        Input::Berthing(Berthing::Mole) => {
                            Transition(Target::history(CompositeState::Mole)).with("to_mole")
                        }
                        _ => Unhandled,
                    }
                }

                #[composite_state(
                    initial = State::Post,
                    history = deep,
                    entry = mole_entry,
                    exit = mole_exit,
                )]
                fn mole() -> Outcome<Self> {
                    Unhandled
                }

                #[state(parent = mole, entry = post_entry)]
                fn post() -> Outcome<Self> {
                    Unhandled
                }

                #[composite_state(
                    parent = mole,
                    initial = State::Pontoon,
                    entry = jetty_entry,
                    exit = jetty_exit,
                )]
                fn jetty() -> Outcome<Self> {
                    Unhandled
                }

                #[state(parent = jetty, entry = pontoon_entry)]
                fn pontoon() -> Outcome<Self> {
                    Unhandled
                }

                #[submachine_state(
                    machine = Gate,
                    field = slip,
                    parent = jetty,
                    entry = slip_entry,
                    exit = slip_exit,
                    exit_point = depart,
                )]
                fn slip() -> Outcome<Self> {
                    Unhandled
                }

                fn depart(_point: gate::Exit) -> Target<Self> {
                    Target::state(State::Landing).with("pier.land")
                }

                fn mole_entry(trace: &mut Trace) {
                    trace.push("mole.entry");
                }

                fn mole_exit(trace: &mut Trace) {
                    trace.push("mole.exit");
                }

                fn post_entry(trace: &mut Trace) {
                    trace.push("post.entry");
                }

                fn jetty_entry(trace: &mut Trace) {
                    trace.push("jetty.entry");
                }

                fn jetty_exit(trace: &mut Trace) {
                    trace.push("jetty.exit");
                }

                fn pontoon_entry(trace: &mut Trace) {
                    trace.push("pontoon.entry");
                }

                fn slip_entry(trace: &mut Trace) {
                    trace.push("slip.entry");
                }

                fn slip_exit(trace: &mut Trace) {
                    trace.push("slip.exit");
                }

                #[effect]
                fn apply(trace: &mut Trace, effect: &'static str) {
                    trace.push(effect);
                }
            }
        }
    };
}
