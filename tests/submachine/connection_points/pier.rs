//! The machines of the history around a submachine state.
//!
//! A pier runs a gate in its submachine state `Slip`, which is inside `Jetty`.
//! `Jetty` is inside `Mole`, and `Mole` records deep history. The continuation
//! of `Slip` maps the exit point `Out` of the gate to `Landing`, which is
//! outside both composite states. A transition of `Mole` to `Landing` leaves
//! `Slip` while the gate is active. The continuation maps the exit point `Back`
//! of the gate to the choice `Home`, which returns the deep history of `Mole`.
//!
//! ```plain
//! Pier                                   Gate
//!   Landing                                Open (initial)
//!   Mole (deep history)                      Go: exit point Out
//!     Post (initial)                         Shut: to Shut
//!     Jetty                                Shut
//!       Pontoon (initial)                    Go: to the choice Turn
//!                                            Shut: to Vent
//!                                          Vent (composite, initial: exit
//!                                                point Out)
//!       Slip: submachine state of Gate     Turn: choice that goes to the exit
//!   Home: choice that goes to the            point Back
//!         history of Mole
//! ```
//!
//! The macro `pier!` writes the machines of one combination of modes, as the
//! macro `washer!` does.

macro_rules! pier {
    ($($parent:ident)?; $($child:ident)?) => {
        /// A child with two exit points.
        pub(crate) mod gate {
            use sotu::prelude::*;

            use crate::signal::{Go, Shut, Trace};

            /// The events of a gate.
            #[derive(Eq, PartialEq, Debug, Event)]
            pub(crate) enum Input {
                Go(Go),
                Shut(Shut),
            }

            /// The exit points of a gate.
            #[derive(Copy, Clone, Eq, PartialEq, Debug)]
            pub(crate) enum Exit {
                Out,
                Back,
            }

            /// A gate.
            #[derive(Default, Debug)]
            pub(crate) struct Gate;

            #[state_machine(
                initial = State::Open,
                event = event: Input,
                context = trace: Trace,
                effect = &'static str,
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
                        Input::Shut(_) => Transition(Target::state(State::Shut).with("gate.shut")),
                    }
                }

                #[state(entry = shut_entry, exit = shut_exit)]
                $($child)? fn shut(trace: &mut Trace, event: &Input) -> Outcome<Self> {
                    trace.push("shut.event");

                    match event {
                        Input::Go(_) => Transition(Target::from(Choice::Turn).with("gate.turn")),
                        Input::Shut(_) => {
                            Transition(Target::from(CompositeState::Vent).with("gate.air"))
                        }
                    }
                }

                #[composite_state(
                    initial = Target::exit(Exit::Out).with("gate.vent"),
                    entry = vent_entry,
                    exit = vent_exit,
                )]
                fn vent() -> Outcome<Self> {
                    Unhandled
                }

                #[choice]
                $($child)? fn turn(trace: &mut Trace) -> Target<Self> {
                    trace.push("gate.choice");

                    Target::exit(Exit::Back).with("gate.back")
                }

                fn shut_entry(trace: &mut Trace) {
                    trace.push("shut.entry");
                }

                fn shut_exit(trace: &mut Trace) {
                    trace.push("shut.exit");
                }

                fn vent_entry(trace: &mut Trace) {
                    trace.push("vent.entry");
                }

                fn vent_exit(trace: &mut Trace) {
                    trace.push("vent.exit");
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
            use crate::signal::{Berthing, Go, Shut, Trace};

            /// The events of the pier: its own orders and the events of the
            /// gate.
            #[derive(Eq, PartialEq, Debug, Event)]
            pub(crate) enum Input {
                Berthing(Berthing),
                Go(Go),
                Shut(Shut),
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
                fn mole(event: &Input) -> Outcome<Self> {
                    match event {
                        Input::Berthing(Berthing::Cast) => {
                            Transition(Target::state(State::Landing).with("cast_off"))
                        }
                        _ => Unhandled,
                    }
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

                fn depart(point: gate::Exit) -> Target<Self> {
                    match point {
                        gate::Exit::Out => Target::state(State::Landing).with("pier.land"),
                        gate::Exit::Back => Target::from(Choice::Home).with("pier.back"),
                    }
                }

                #[choice]
                $($parent)? fn home(trace: &mut Trace) -> Target<Self> {
                    trace.push("pier.choice");

                    Target::history(CompositeState::Mole).with("pier.return")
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
