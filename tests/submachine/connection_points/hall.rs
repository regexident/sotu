//! The machines of the entry points.
//!
//! A hall runs a door in its submachine state `Doorway`. The door has several
//! entry points. The hall can enter the doorway through the default entry of the
//! door or through each entry point.
//!
//! ```plain
//! Hall                                   Door
//!   Lobby                                  Front (initial)
//!                                            Closed (initial)
//!   Doorway: submachine state of Door      Ajar     (entry point Ajar)
//!                                          Locked   (entry point Locked)
//!                                          Frame (shallow history)
//!                                            Hinge (initial and default)
//!                                            Latch  (entry point Latch)
//! ```
//!
//! The entry point `Recall` of the door goes to the history of `Frame`.
//!
//! The macro `hall!` writes the machines of one combination of modes. A
//! function of the hall or of the door is `async` if the tokens before the
//! semicolon or after it are `async`. The entry point function of the door is
//! never `async`.

macro_rules! hall {
    ($($parent:ident)?; $($child:ident)?) => {
        /// A child with entry points to states and to a composite state history.
        pub(crate) mod door {
            use sotu::prelude::*;

            use crate::signal::{Knock, Trace};

            /// The events of a door.
            #[derive(Eq, PartialEq, Debug, Event)]
            pub(crate) enum Input {
                Knock(Knock),
            }

            /// The entry points of a door.
            #[derive(Copy, Clone, Eq, PartialEq, Debug)]
            pub(crate) enum Entry {
                Ajar,
                Locked,
                Latch,
                Recall,
            }

            /// A door.
            #[derive(Default, Debug)]
            pub(crate) struct Door;

            #[state_machine(
                initial = Target::from(CompositeState::Front).with("door.initial"),
                event = event: Input,
                context = trace: Trace,
                effect = &'static str,
                entry_point = Entry,
                visibility = pub(crate),
                derive(Copy, Clone, Eq, PartialEq, Debug),
            )]
            impl Door {
                #[composite_state(
                    initial = Target::from(State::Closed).with("front.initial"),
                    entry = front_entry,
                )]
                fn front() -> Outcome<Self> {
                    Unhandled
                }

                #[state(parent = front, entry = closed_entry, exit = closed_exit)]
                $($child)? fn closed(trace: &mut Trace, event: &Input) -> Outcome<Self> {
                    trace.push("closed.event");

                    match event {
                        Input::Knock(_) => Transition(State::Ajar.into()).with("knock"),
                    }
                }

                #[state(entry = ajar_entry, exit = ajar_exit)]
                fn ajar(trace: &mut Trace, event: &Input) -> Outcome<Self> {
                    trace.push("ajar.event");

                    match event {
                        Input::Knock(_) => Unhandled,
                    }
                }

                #[state(entry = locked_entry)]
                fn locked() -> Outcome<Self> {
                    Unhandled
                }

                #[composite_state(
                    initial = Target::from(State::Hinge).with("frame.initial"),
                    history = shallow(Target::from(State::Hinge).with("frame.default")),
                    entry = frame_entry,
                    exit = frame_exit,
                )]
                fn frame() -> Outcome<Self> {
                    Unhandled
                }

                #[state(parent = frame, entry = hinge_entry)]
                fn hinge() -> Outcome<Self> {
                    Unhandled
                }

                #[state(parent = frame, entry = latch_entry, exit = latch_exit)]
                fn latch() -> Outcome<Self> {
                    Unhandled
                }

                #[entry_point]
                fn enter(entry: Entry) -> Target<Self> {
                    match entry {
                        Entry::Ajar => Target::state(State::Ajar).with("door.ajar"),
                        Entry::Locked => Target::state(State::Locked).with("door.locked"),
                        Entry::Latch => Target::state(State::Latch).with("door.latch"),
                        Entry::Recall => {
                            Target::history(CompositeState::Frame).with("door.recall")
                        }
                    }
                }

                fn frame_entry(trace: &mut Trace) {
                    trace.push("frame.entry");
                }

                fn frame_exit(trace: &mut Trace) {
                    trace.push("frame.exit");
                }

                fn hinge_entry(trace: &mut Trace) {
                    trace.push("hinge.entry");
                }

                fn latch_entry(trace: &mut Trace) {
                    trace.push("latch.entry");
                }

                fn latch_exit(trace: &mut Trace) {
                    trace.push("latch.exit");
                }

                fn front_entry(trace: &mut Trace) {
                    trace.push("front.entry");
                }

                fn closed_entry(trace: &mut Trace) {
                    trace.push("closed.entry");
                }

                fn closed_exit(trace: &mut Trace) {
                    trace.push("closed.exit");
                }

                fn ajar_entry(trace: &mut Trace) {
                    trace.push("ajar.entry");
                }

                fn ajar_exit(trace: &mut Trace) {
                    trace.push("ajar.exit");
                }

                fn locked_entry(trace: &mut Trace) {
                    trace.push("locked.entry");
                }

                #[effect]
                fn apply(trace: &mut Trace, effect: &'static str) {
                    trace.push(effect);
                }
            }
        }

        /// A parent that enters a door through the entry points of the door.
        pub(crate) mod hall {
            use sotu::prelude::*;

            use super::door::{self, Door};
            use crate::signal::{Command, Knock, Point, Trace};

            /// The events of the hall: its own commands and the events of the
            /// door.
            #[derive(Eq, PartialEq, Debug, Event)]
            pub(crate) enum Input {
                Command(Command),
                Knock(Knock),
            }

            /// A hall that owns a door.
            #[derive(Default, Debug)]
            pub(crate) struct Hall {
                pub(crate) door: sotu::Submachine<Door>,
            }

            #[state_machine(
                initial = State::Lobby,
                event = event: Input,
                context = trace: Trace,
                effect = &'static str,
                visibility = pub(crate),
                derive(Clone, Eq, PartialEq, Debug),
            )]
            impl Hall {
                #[state(entry = lobby_entry, exit = lobby_exit)]
                $($parent)? fn lobby(trace: &mut Trace, event: &Input) -> Outcome<Self> {
                    trace.push("lobby.event");

                    match event {
                        Input::Command(Command::Enter) => {
                            Transition(State::doorway()).with("enter")
                        }
                        Input::Command(Command::EnterAjar) => {
                            Transition(State::doorway_via(door::Entry::Ajar)).with("enter.ajar")
                        }
                        Input::Command(Command::EnterLocked) => {
                            Transition(State::doorway_via(door::Entry::Locked))
                                .with("enter.locked")
                        }
                        Input::Command(Command::EnterAt(point)) => {
                            let entry = match point {
                                Point::Latch => door::Entry::Latch,
                                Point::Recall => door::Entry::Recall,
                            };

                            Transition(State::doorway_via(entry)).with("enter.at")
                        }
                        _ => Unhandled,
                    }
                }

                #[submachine_state(
                    machine = Door,
                    field = door,
                    entry = doorway_entry,
                    exit = doorway_exit,
                )]
                fn doorway(trace: &mut Trace, event: &Input) -> Outcome<Self> {
                    trace.push("doorway.event");

                    match event {
                        Input::Command(Command::Leave) => {
                            Transition(State::Lobby.into()).with("leave")
                        }
                        _ => Unhandled,
                    }
                }

                fn lobby_entry(trace: &mut Trace) {
                    trace.push("lobby.entry");
                }

                fn lobby_exit(trace: &mut Trace) {
                    trace.push("lobby.exit");
                }

                fn doorway_entry(trace: &mut Trace) {
                    trace.push("doorway.entry");
                }

                fn doorway_exit(trace: &mut Trace) {
                    trace.push("doorway.exit");
                }

                #[effect]
                fn apply(trace: &mut Trace, effect: &'static str) {
                    trace.push(effect);
                }
            }
        }
    };
}
