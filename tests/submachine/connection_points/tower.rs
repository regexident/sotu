//! The machines of the nested entry points and exit points.
//!
//! A tower runs a shaft in its submachine state `Hold`, and the shaft runs a
//! cell in its submachine state `Slot`. Each of the three machines has its own
//! error type, which converts into the error type of the machine above it.
//!
//! The entry point `Low` of the shaft enters `Slot` through the entry point
//! `Deep` of the cell. The continuation of `Slot` maps the exit point `Out` of
//! the cell to the exit point `Up` of the shaft. The continuation of `Hold` maps
//! `Up` to `Done`.
//!
//! A composite state contains each of these submachine states: `Base` contains
//! `Hold` in the tower, and `Well` contains `Slot` in the shaft. A transition to
//! an exit point leaves the composite state, and the terminate pseudostate does
//! not. The choice of the shaft is in `Well`.
//!
//! The cell selects its exit point with the field `exit`. The continuation of
//! `Slot` maps `Halt` to the terminate pseudostate, `Sink` to the exit point
//! `Down` of the shaft and `Check` to a choice of the shaft that fails. The
//! continuation of `Hold` maps `Down` to the terminate pseudostate. Other fields
//! make an exit behavior or the effects of the cell or of the shaft fail.
//!
//! The macro `tower!` writes the machines of one combination of modes, as the
//! macro `washer!` does.

macro_rules! tower {
    ($($parent:ident)?; $($child:ident)?) => {
        /// The grandchild: it has an entry point, an exit point and an error.
        pub(crate) mod cell {
            use sotu::prelude::*;

            use crate::signal::{Hit, Lock, Press, Trace};

            /// The events of a cell.
            #[derive(Eq, PartialEq, Debug, Event)]
            pub(crate) enum Input {
                Press(Press),
                Hit(Hit),
                Lock(Lock),
            }

            /// The entry points of a cell.
            #[derive(Copy, Clone, Eq, PartialEq, Debug)]
            pub(crate) enum Entry {
                Deep,
            }

            /// The exit points of a cell.
            #[derive(Copy, Clone, Default, Eq, PartialEq, Debug)]
            pub(crate) enum Exit {
                #[default]
                Out,
                Halt,
                Sink,
                Check,
            }

            /// The error of a cell.
            #[derive(Copy, Clone, Eq, PartialEq, Debug)]
            pub(crate) struct Cause;

            /// A cell. `Deep` leaves through the exit point `exit`.
            #[derive(Default, Debug)]
            pub(crate) struct Cell {
                pub(crate) exit: Exit,
                pub(crate) fail_exit: bool,
                pub(crate) fail_effect: bool,
            }

            #[state_machine(
                initial = State::Start,
                event = event: Input,
                context = trace: Trace,
                effect = &'static str,
                error = Cause,
                entry_point = Entry,
                exit_point = Exit,
                visibility = pub(crate),
                derive(Copy, Clone, Eq, PartialEq, Debug),
            )]
            impl Cell {
                #[state]
                $($child)? fn start(trace: &mut Trace, event: &Input) -> Result<Outcome<Self>, Cause> {
                    trace.push("start.event");

                    match event {
                        Input::Press(_) => {
                            Ok(Transition(Target::exit(Exit::Out).with("cell.start.press")))
                        }
                        Input::Hit(_) => Err(Cause),
                        Input::Lock(_) => Ok(Transition(State::Locked.into())),
                    }
                }

                #[state(entry = deep_entry, exit = deep_exit)]
                fn deep(&self, trace: &mut Trace, event: &Input) -> Result<Outcome<Self>, Cause> {
                    trace.push("deep.event");

                    match event {
                        Input::Press(_) => {
                            Ok(Transition(Target::exit(self.exit).with("cell.press")))
                        }
                        Input::Hit(_) => Err(Cause),
                        Input::Lock(_) => Ok(Transition(State::Locked.into())),
                    }
                }

                #[state(entry = locked_entry, exit = locked_exit, completion = locked_completion)]
                fn locked() -> Outcome<Self> {
                    Unhandled
                }

                #[entry_point]
                fn enter(entry: Entry) -> Target<Self> {
                    match entry {
                        Entry::Deep => Target::state(State::Deep).with("cell.deep"),
                    }
                }

                fn deep_entry(trace: &mut Trace) {
                    trace.push("deep.entry");
                }

                fn deep_exit(&self, trace: &mut Trace) -> Result<(), Cause> {
                    trace.push("deep.exit");

                    match self.fail_exit {
                        true => Err(Cause),
                        false => Ok(()),
                    }
                }

                fn locked_entry(trace: &mut Trace) {
                    trace.push("locked.entry");
                }

                fn locked_exit(trace: &mut Trace) {
                    trace.push("locked.exit");
                }

                $($child)? fn locked_completion(trace: &mut Trace) -> Outcome<Self> {
                    trace.push("locked.completion");

                    Transition(Target::exit(Exit::Out).with("cell.lock"))
                }

                #[effect]
                fn apply(&self, trace: &mut Trace, effect: &'static str) -> Result<(), Cause> {
                    trace.push(effect);

                    match self.fail_effect {
                        true => Err(Cause),
                        false => Ok(()),
                    }
                }
            }
        }

        /// The child: it runs a cell and has an entry point and an exit point
        /// of its own.
        pub(crate) mod shaft {
            use sotu::prelude::*;

            use super::cell::{self, Cell};
            use crate::signal::{Hit, Lock, Press, Trace};

            /// The events of a shaft: the events of the cell.
            #[derive(Eq, PartialEq, Debug, Event)]
            pub(crate) enum Input {
                Press(Press),
                Hit(Hit),
                Lock(Lock),
            }

            /// The entry points of a shaft.
            #[derive(Copy, Clone, Eq, PartialEq, Debug)]
            pub(crate) enum Entry {
                Low,
            }

            /// The exit points of a shaft.
            #[derive(Copy, Clone, Eq, PartialEq, Debug)]
            pub(crate) enum Exit {
                Up,
                Down,
            }

            /// The error of a shaft. It holds the error of the cell.
            #[derive(Copy, Clone, Eq, PartialEq, Debug)]
            pub(crate) enum Fault {
                Cell(cell::Cause),
                Exit,
                Effect,
                Check,
            }

            impl From<cell::Cause> for Fault {
                fn from(cause: cell::Cause) -> Self {
                    Self::Cell(cause)
                }
            }

            /// A shaft that owns a cell.
            #[derive(Default, Debug)]
            pub(crate) struct Shaft {
                pub(crate) cell: sotu::Submachine<Cell>,
                pub(crate) fail_exit: bool,
                pub(crate) fail_effect: bool,
            }

            #[state_machine(
                initial = State::Rest,
                event = event: Input,
                context = trace: Trace,
                effect = &'static str,
                error = Fault,
                entry_point = Entry,
                exit_point = Exit,
                visibility = pub(crate),
                derive(Clone, Eq, PartialEq, Debug),
            )]
            impl Shaft {
                #[state]
                $($child)? fn rest(trace: &mut Trace, event: &Input) -> Outcome<Self> {
                    trace.push("rest.event");

                    match event {
                        Input::Press(_) => Transition(State::slot()).with("shaft.descend"),
                        Input::Hit(_) | Input::Lock(_) => Unhandled,
                    }
                }

                #[composite_state(initial = State::slot(), entry = well_entry, exit = well_exit)]
                fn well() -> Outcome<Self> {
                    Unhandled
                }

                #[submachine_state(
                    machine = Cell,
                    field = cell,
                    parent = well,
                    entry = slot_entry,
                    exit = slot_exit,
                    exit_point = pass,
                )]
                fn slot() -> Outcome<Self> {
                    Unhandled
                }

                #[entry_point]
                fn enter(entry: Entry) -> Target<Self> {
                    match entry {
                        Entry::Low => State::slot_via(cell::Entry::Deep).with("shaft.low"),
                    }
                }

                fn pass(point: cell::Exit) -> Target<Self> {
                    match point {
                        cell::Exit::Out => Target::exit(Exit::Up).with("shaft.up"),
                        cell::Exit::Halt => Target::terminate().with("shaft.halt"),
                        cell::Exit::Sink => Target::exit(Exit::Down).with("shaft.sink"),
                        cell::Exit::Check => Choice::Checked.into(),
                    }
                }

                #[choice(parent = well)]
                $($child)? fn checked(trace: &mut Trace) -> Result<Target<Self>, Fault> {
                    trace.push("shaft.checked");

                    Err(Fault::Check)
                }

                fn well_entry(trace: &mut Trace) {
                    trace.push("well.entry");
                }

                fn well_exit(trace: &mut Trace) {
                    trace.push("well.exit");
                }

                fn slot_entry(trace: &mut Trace) {
                    trace.push("slot.entry");
                }

                fn slot_exit(&self, trace: &mut Trace) -> Result<(), Fault> {
                    trace.push("slot.exit");

                    match self.fail_exit {
                        true => Err(Fault::Exit),
                        false => Ok(()),
                    }
                }

                #[effect]
                fn apply(&self, trace: &mut Trace, effect: &'static str) -> Result<(), Fault> {
                    trace.push(effect);

                    match self.fail_effect {
                        true => Err(Fault::Effect),
                        false => Ok(()),
                    }
                }
            }
        }

        /// The parent: it runs a shaft and enters it through its entry point.
        pub(crate) mod tower {
            use sotu::prelude::*;

            use super::shaft::{self, Shaft};
            use crate::signal::{Hit, Lock, Press, Task, Trace};

            /// The events of the tower: its own tasks and the events of the
            /// shaft.
            #[derive(Eq, PartialEq, Debug, Event)]
            pub(crate) enum Input {
                Task(Task),
                Press(Press),
                Hit(Hit),
                Lock(Lock),
            }

            /// The error of the tower. It holds the error of the shaft.
            #[derive(Copy, Clone, Eq, PartialEq, Debug)]
            pub(crate) enum Error {
                Shaft(shaft::Fault),
            }

            impl From<shaft::Fault> for Error {
                fn from(fault: shaft::Fault) -> Self {
                    Self::Shaft(fault)
                }
            }

            /// A tower that owns a shaft.
            #[derive(Default, Debug)]
            pub(crate) struct Tower {
                pub(crate) shaft: sotu::Submachine<Shaft>,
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
            impl Tower {
                #[state]
                $($parent)? fn idle(trace: &mut Trace, event: &Input) -> Outcome<Self> {
                    trace.push("idle.event");

                    match event {
                        Input::Task(Task::Enter) => Transition(State::hold()).with("enter"),
                        Input::Task(Task::EnterLow) => {
                            Transition(State::hold_via(shaft::Entry::Low)).with("enter.low")
                        }
                        _ => Unhandled,
                    }
                }

                #[composite_state(initial = State::hold(), entry = base_entry, exit = base_exit)]
                fn base() -> Outcome<Self> {
                    Unhandled
                }

                #[submachine_state(
                    machine = Shaft,
                    field = shaft,
                    parent = base,
                    entry = hold_entry,
                    exit = hold_exit,
                    exit_point = drop,
                )]
                fn hold() -> Outcome<Self> {
                    Unhandled
                }

                #[state(entry = done_entry)]
                fn done() -> Outcome<Self> {
                    Unhandled
                }

                fn drop(point: shaft::Exit) -> Target<Self> {
                    match point {
                        shaft::Exit::Up => Target::state(State::Done).with("tower.done"),
                        shaft::Exit::Down => Target::terminate().with("tower.halt"),
                    }
                }

                fn base_entry(trace: &mut Trace) {
                    trace.push("base.entry");
                }

                fn base_exit(trace: &mut Trace) {
                    trace.push("base.exit");
                }

                fn hold_entry(trace: &mut Trace) {
                    trace.push("hold.entry");
                }

                fn hold_exit(trace: &mut Trace) {
                    trace.push("hold.exit");
                }

                fn done_entry(trace: &mut Trace) {
                    trace.push("done.entry");
                }

                #[effect]
                fn apply(trace: &mut Trace, effect: &'static str) {
                    trace.push(effect);
                }
            }
        }
    };
}
