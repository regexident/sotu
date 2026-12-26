//! The machines of the exit points.
//!
//! A washer runs a lid in its submachine states `Filling` and `Draining`. The
//! lid has the exit points `Closed` and `Jammed`. Each submachine state has a
//! continuation that maps an exit point of its lid to a target.
//!
//! ```plain
//! Washer                                 Lid
//!   Idle                                   Up (initial)
//!   Filling: submachine state of Lid         Close: exit point Closed
//!   Draining: submachine state of Lid        Jam: exit point Jammed
//!   Washing                                  Break: the handler fails
//!                                            Seal: goes to Sealed
//!                                            Latch: goes to Latched
//!                                            Sort: goes to Sorting
//!                                          Sealed: final state
//!                                          Latched: completes to Closed
//!                                          Sorting: completes to the choice
//!                                            Sorted, which returns Jammed
//! ```
//!
//! The continuation of `Filling` goes to `Washing` for the exit point `Closed`
//! and to `Idle` for `Jammed`. The continuation of `Draining` goes to the choice
//! `Checked` for each exit point. The choice fails if the field `refuse` is set,
//! and goes to `Idle` otherwise. If the lid reaches its final state, the
//! completion function of `Filling` goes to `Idle`.
//!
//! A wringer runs a lid in submachine states that are in the composite state
//! `Cycle`, so that a test sees which continuations exit `Cycle`.
//!
//! ```plain
//! Wringer (exit point Out)
//!   Idle
//!   Cycle (initial: Paused)
//!     Paused
//!     Rinsing: submachine state of Lid
//!     Spinning: submachine state of Lid
//!     Decide: choice that goes to Done, or to Rinsing if `revisit` is set
//!   Done
//! ```
//!
//! The continuation of `Rinsing` goes to the choice `Decide` for the exit point
//! `Closed` and to `Rinsing` itself for `Jammed`. The continuation of
//! `Spinning` goes to the terminate pseudostate for `Closed` and to the exit
//! point `Out` of the wringer for `Jammed`.
//!
//! The macro `washer!` writes the machines of one combination of modes. A
//! function of the washer or of the lid is `async` if the tokens before the
//! semicolon or after it are `async`. The continuations are never `async`.

macro_rules! washer {
    ($($parent:ident)?; $($child:ident)?) => {
        /// A child with two exit points. Its exit behavior of `Up` and its effects
        /// fail when a flag says so.
        pub(crate) mod lid {
            use sotu::prelude::*;

            use crate::signal::{Break, Close, Jam, Latch, Seal, Sort, Trace};

            /// The events of a lid.
            #[derive(Eq, PartialEq, Debug, Event)]
            pub(crate) enum Input {
                Close(Close),
                Jam(Jam),
                Seal(Seal),
                Break(Break),
                Latch(Latch),
                Sort(Sort),
            }

            /// The exit points of a lid.
            #[derive(Copy, Clone, Eq, PartialEq, Debug)]
            pub(crate) enum Exit {
                Closed,
                Jammed,
            }

            /// The error of a lid.
            #[derive(Copy, Clone, Eq, PartialEq, Debug)]
            pub(crate) struct Fault;

            /// A lid.
            #[derive(Default, Debug)]
            pub(crate) struct Lid {
                pub(crate) fail_exit: bool,
                pub(crate) fail_effect: bool,
            }

            #[state_machine(
                initial = State::Up,
                event = event: Input,
                context = trace: Trace,
                effect = &'static str,
                error = Fault,
                exit_point = Exit,
                visibility = pub(crate),
                derive(Copy, Clone, Eq, PartialEq, Debug),
            )]
            impl Lid {
                #[state(exit = up_exit)]
                $($child)? fn up(trace: &mut Trace, event: &Input) -> Result<Outcome<Self>, Fault> {
                    trace.push("up.event");

                    match event {
                        Input::Close(_) => {
                            Ok(Transition(Target::exit(Exit::Closed).with("lid.close")))
                        }
                        Input::Jam(_) => Ok(Transition(Target::exit(Exit::Jammed).with("lid.jam"))),
                        Input::Seal(_) => Ok(Transition(State::Sealed.into()).with("lid.seal")),
                        Input::Break(_) => Err(Fault),
                        Input::Latch(_) => Ok(Transition(State::Latched.into())),
                        Input::Sort(_) => Ok(Transition(State::Sorting.into())),
                    }
                }

                #[state(entry = latched_entry, exit = latched_exit, completion = latched_completion)]
                fn latched() -> Outcome<Self> {
                    Unhandled
                }

                #[state(entry = sorting_entry, exit = sorting_exit, completion = sorting_completion)]
                fn sorting() -> Outcome<Self> {
                    Unhandled
                }

                #[choice]
                $($child)? fn sorted(trace: &mut Trace) -> Result<Target<Self>, Fault> {
                    trace.push("lid.sorted");

                    Ok(Target::exit(Exit::Jammed).with("lid.sort"))
                }

                #[final_state]
                fn sealed() {}

                fn up_exit(&self, trace: &mut Trace) -> Result<(), Fault> {
                    trace.push("up.exit");

                    match self.fail_exit {
                        true => Err(Fault),
                        false => Ok(()),
                    }
                }

                fn latched_entry(trace: &mut Trace) {
                    trace.push("latched.entry");
                }

                fn latched_exit(trace: &mut Trace) {
                    trace.push("latched.exit");
                }

                $($child)? fn latched_completion(trace: &mut Trace) -> Outcome<Self> {
                    trace.push("latched.completion");

                    Transition(Target::exit(Exit::Closed).with("lid.latch"))
                }

                fn sorting_entry(trace: &mut Trace) {
                    trace.push("sorting.entry");
                }

                fn sorting_exit(trace: &mut Trace) {
                    trace.push("sorting.exit");
                }

                $($child)? fn sorting_completion(trace: &mut Trace) -> Outcome<Self> {
                    trace.push("sorting.completion");

                    Transition(Choice::Sorted.into())
                }

                #[effect]
                fn apply(&self, trace: &mut Trace, effect: &'static str) -> Result<(), Fault> {
                    trace.push(effect);

                    match self.fail_effect {
                        true => Err(Fault),
                        false => Ok(()),
                    }
                }
            }
        }

        /// A parent with two continuations.
        pub(crate) mod washer {
            use sotu::prelude::*;

            use super::lid::{self, Lid};
            use crate::signal::{Break, Close, Jam, Latch, Order, Seal, Sort, Trace};

            /// The events of the washer: its own orders and the events of the
            /// lid.
            #[derive(Eq, PartialEq, Debug, Event)]
            pub(crate) enum Input {
                Order(Order),
                Close(Close),
                Jam(Jam),
                Seal(Seal),
                Break(Break),
                Latch(Latch),
                Sort(Sort),
            }

            /// The error of the washer. It holds the error of the lid.
            #[derive(Copy, Clone, Eq, PartialEq, Debug)]
            pub(crate) enum Error {
                Lid(lid::Fault),
                Overflow,
                Exit,
            }

            impl From<lid::Fault> for Error {
                fn from(fault: lid::Fault) -> Self {
                    Self::Lid(fault)
                }
            }

            /// A washer that owns one lid for each submachine state.
            #[derive(Default, Debug)]
            pub(crate) struct Washer {
                pub(crate) front: sotu::Submachine<Lid>,
                pub(crate) back: sotu::Submachine<Lid>,
                /// Makes the choice that the continuation of `Draining` targets
                /// fail.
                pub(crate) refuse: bool,
                /// Makes the exit behavior of `Filling` fail.
                pub(crate) fail_exit: bool,
            }

            #[state_machine(
                initial = State::Idle,
                event = event: Input,
                context = trace: Trace,
                effect = &'static str,
                error = Error,
                visibility = pub(crate),
                derive(Clone, Eq, PartialEq, Debug),
            )]
            impl Washer {
                #[state]
                $($parent)? fn idle(trace: &mut Trace, event: &Input) -> Outcome<Self> {
                    trace.push("idle.event");

                    match event {
                        Input::Order(Order::Fill) => Transition(State::filling()).with("fill"),
                        Input::Order(Order::Drain) => Transition(State::draining()).with("drain"),
                        _ => Unhandled,
                    }
                }

                #[submachine_state(
                    machine = Lid,
                    field = front,
                    entry = filling_entry,
                    exit = filling_exit,
                    completion = filling_completion,
                    exit_point = land,
                )]
                fn filling(trace: &mut Trace, event: &Input) -> Outcome<Self> {
                    trace.push("filling.event");

                    match event {
                        Input::Jam(_) => Handled,
                        _ => Unhandled,
                    }
                }

                #[submachine_state(machine = Lid, field = back, exit_point = land_checked)]
                fn draining(trace: &mut Trace) -> Outcome<Self> {
                    trace.push("draining.event");

                    Unhandled
                }

                #[state(entry = washing_entry)]
                fn washing() -> Outcome<Self> {
                    Unhandled
                }

                fn land(point: lid::Exit) -> Target<Self> {
                    match point {
                        lid::Exit::Closed => Target::state(State::Washing).with("washer.start"),
                        lid::Exit::Jammed => Target::state(State::Idle).with("washer.jam"),
                    }
                }

                fn land_checked(_point: lid::Exit) -> Target<Self> {
                    Choice::Checked.into()
                }

                #[choice]
                $($parent)? fn checked(&self, trace: &mut Trace) -> Result<Target<Self>, Error> {
                    if self.refuse {
                        trace.push("checked.refused");

                        return Err(Error::Overflow);
                    }

                    trace.push("checked.closed");

                    Ok(Target::state(State::Idle).with("washer.reset"))
                }

                fn filling_entry(trace: &mut Trace) {
                    trace.push("filling.entry");
                }

                fn filling_exit(&self, trace: &mut Trace) -> Result<(), Error> {
                    trace.push("filling.exit");

                    match self.fail_exit {
                        true => Err(Error::Exit),
                        false => Ok(()),
                    }
                }

                $($parent)? fn filling_completion(trace: &mut Trace) -> Outcome<Self> {
                    trace.push("filling.completion");

                    Transition(State::Idle.into()).with("washer.sealed")
                }

                fn washing_entry(trace: &mut Trace) {
                    trace.push("washing.entry");
                }

                #[effect]
                fn apply(trace: &mut Trace, effect: &'static str) {
                    trace.push(effect);
                }
            }
        }

        /// A parent with two submachine states in a composite state and an exit
        /// point of its own.
        pub(crate) mod wringer {
            use sotu::prelude::*;

            use super::lid::{self, Lid};
            use crate::signal::{Break, Close, Jam, Latch, Order, Seal, Sort, Trace};

            /// The events of the wringer: its own orders and the events of the
            /// lid.
            #[derive(Eq, PartialEq, Debug, Event)]
            pub(crate) enum Input {
                Order(Order),
                Close(Close),
                Jam(Jam),
                Seal(Seal),
                Break(Break),
                Latch(Latch),
                Sort(Sort),
            }

            /// The exit point of a wringer.
            #[derive(Copy, Clone, Eq, PartialEq, Debug)]
            pub(crate) enum Exit {
                Out,
            }

            /// The error of the wringer. It holds the error of the lid.
            #[derive(Copy, Clone, Eq, PartialEq, Debug)]
            pub(crate) enum Error {
                Lid(lid::Fault),
                Exit,
                Effect,
            }

            impl From<lid::Fault> for Error {
                fn from(fault: lid::Fault) -> Self {
                    Self::Lid(fault)
                }
            }

            /// A wringer that owns one lid for each submachine state.
            #[derive(Default, Debug)]
            pub(crate) struct Wringer {
                pub(crate) front: sotu::Submachine<Lid>,
                pub(crate) back: sotu::Submachine<Lid>,
                /// Makes the choice `Decide` return to `Rinsing`.
                pub(crate) revisit: bool,
                /// Makes the exit behavior of `Spinning` fail.
                pub(crate) fail_exit: bool,
                /// Makes the effects of the wringer fail.
                pub(crate) fail_effect: bool,
            }

            #[state_machine(
                initial = State::Idle,
                event = event: Input,
                context = trace: Trace,
                effect = &'static str,
                error = Error,
                exit_point = Exit,
                visibility = pub(crate),
                derive(Clone, Eq, PartialEq, Debug),
            )]
            impl Wringer {
                #[state]
                $($parent)? fn idle(trace: &mut Trace, event: &Input) -> Outcome<Self> {
                    trace.push("idle.event");

                    match event {
                        Input::Order(Order::Fill) => Transition(State::rinsing()).with("rinse"),
                        Input::Order(Order::Drain) => Transition(State::spinning()).with("spin"),
                        _ => Unhandled,
                    }
                }

                #[composite_state(initial = State::Paused, entry = cycle_entry, exit = cycle_exit)]
                fn cycle() -> Outcome<Self> {
                    Unhandled
                }

                #[state(parent = cycle)]
                fn paused() -> Outcome<Self> {
                    Unhandled
                }

                #[submachine_state(
                    machine = Lid,
                    field = front,
                    parent = cycle,
                    entry = rinsing_entry,
                    exit = rinsing_exit,
                    exit_point = after_rinsing,
                )]
                fn rinsing() -> Outcome<Self> {
                    Unhandled
                }

                #[submachine_state(
                    machine = Lid,
                    field = back,
                    parent = cycle,
                    entry = spinning_entry,
                    exit = spinning_exit,
                    exit_point = after_spinning,
                )]
                fn spinning() -> Outcome<Self> {
                    Unhandled
                }

                #[state(entry = done_entry)]
                fn done() -> Outcome<Self> {
                    Unhandled
                }

                fn after_rinsing(point: lid::Exit) -> Target<Self> {
                    match point {
                        lid::Exit::Closed => Choice::Decide.into(),
                        lid::Exit::Jammed => State::rinsing().with("wringer.again"),
                    }
                }

                fn after_spinning(point: lid::Exit) -> Target<Self> {
                    match point {
                        lid::Exit::Closed => Target::terminate().with("wringer.halt"),
                        lid::Exit::Jammed => Target::exit(Exit::Out).with("wringer.quit"),
                    }
                }

                #[choice(parent = cycle)]
                $($parent)? fn decide(&self, trace: &mut Trace) -> Target<Self> {
                    trace.push("wringer.decide");

                    match self.revisit {
                        true => State::rinsing().with("wringer.decided"),
                        false => Target::from(State::Done).with("wringer.decided"),
                    }
                }

                fn cycle_entry(trace: &mut Trace) {
                    trace.push("cycle.entry");
                }

                fn cycle_exit(trace: &mut Trace) {
                    trace.push("cycle.exit");
                }

                fn rinsing_entry(trace: &mut Trace) {
                    trace.push("rinsing.entry");
                }

                fn rinsing_exit(trace: &mut Trace) {
                    trace.push("rinsing.exit");
                }

                fn spinning_entry(trace: &mut Trace) {
                    trace.push("spinning.entry");
                }

                fn spinning_exit(&self, trace: &mut Trace) -> Result<(), Error> {
                    trace.push("spinning.exit");

                    match self.fail_exit {
                        true => Err(Error::Exit),
                        false => Ok(()),
                    }
                }

                fn done_entry(trace: &mut Trace) {
                    trace.push("done.entry");
                }

                #[effect]
                fn apply(&self, trace: &mut Trace, effect: &'static str) -> Result<(), Error> {
                    trace.push(effect);

                    match self.fail_effect {
                        true => Err(Error::Effect),
                        false => Ok(()),
                    }
                }
            }
        }
    };
}
