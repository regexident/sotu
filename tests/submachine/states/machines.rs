//! The washer, the dryer and their children, written with the attributes of
//! the crate.
//!
//! A laundry runs a washer in its submachine state `Washing` and a dryer in its
//! submachine state `Drying`. A washer runs a door in its submachine state
//! `Loading` and a hatch in its submachine state `Draining`. A dryer runs a
//! hatch in its submachine state `Venting` and has no recovery function. The
//! door has two exit points. The continuation of `Loading` maps `Out` to `Idle`
//! and `Quit` to the exit point of the washer, which the laundry maps to
//! `Resting`.
//!
//! ```plain
//! Laundry (recovery)
//!   Cellar (composite, handles no event)
//!     Washing (initial): submachine state of Washer
//!   Drying: submachine state of Dryer
//!   Resting
//!
//! Washer (recovery)                      Dryer (no recovery)
//!   Idle                                   Idle
//!   Tub (composite, deep history)          Venting: submachine state of Hatch
//!     Loading: submachine state of Door
//!   Draining: submachine state of Hatch
//!   exit point Unloaded
//!
//! Door (recovery)                        Hatch (no recovery)
//!   Closed (initial)                       Shut (initial)
//!   Opened                                 Ajar
//!   Sealed (final)
//!   exit points Out and Quit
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
            pub(crate) use crate::Trace;

            /// Opens a door.
            #[derive(Copy, Clone, Eq, PartialEq, Debug)]
            pub(crate) struct Open;

            /// Closes a door.
            #[derive(Copy, Clone, Eq, PartialEq, Debug)]
            pub(crate) struct Close;

            /// Makes a closed door or a shut hatch take a transition whose
            /// effect fails.
            #[derive(Copy, Clone, Eq, PartialEq, Debug)]
            pub(crate) struct Jam;

            /// Makes a closed door end the root machine.
            #[derive(Copy, Clone, Eq, PartialEq, Debug)]
            pub(crate) struct Halt;

            /// The events of the washer and of the dryer that no child
            /// handles.
            #[derive(Copy, Clone, Eq, PartialEq, Debug)]
            pub(crate) enum Command {
                /// Enters `Loading` with the variant of the state as the
                /// target.
                Load,
                /// Enters `Loading` with the target of its function.
                Fill,
                /// Enters `Loading` through an entry point of the door.
                Reload,
                /// Enters the submachine state that runs a hatch.
                Drain,
                /// Leaves a submachine state.
                Stop,
                /// Is handled by the handler of a submachine state.
                Rinse,
                /// Is answered by a submachine state with a local transition,
                /// which is ill-formed.
                Restart,
                /// Enters `Loading` again after it was left: from `Resting` with
                /// the default entry of the washer, and in the washer with the
                /// history of `Tub`.
                Recall,
            }
        }

        /// A child with a recovery function, an entry behavior that can fail,
        /// completion functions, a final state and an exit point.
        pub(crate) mod door {
            use sotu::prelude::*;

            use super::signal::{Close, Halt, Jam, Open, Trace};

            /// The events of a door.
            #[derive(Eq, PartialEq, Debug, Event)]
            pub(crate) enum Input {
                Open(Open),
                Close(Close),
                Jam(Jam),
                Halt(Halt),
            }

            /// The error of a door.
            #[derive(Copy, Clone, Eq, PartialEq, Debug)]
            pub(crate) enum Fault {
                Effect,
                Entry,
                Completion,
            }

            /// The target that the recovery function of a door returns.
            #[derive(Copy, Clone, Default, Eq, PartialEq, Debug)]
            pub(crate) enum Recovery {
                #[default]
                Closed,
                Sealed,
                Terminate,
                /// The exit point.
                Leave,
            }

            /// The exit points of a door.
            #[derive(Copy, Clone, Eq, PartialEq, Debug)]
            pub(crate) enum Exit {
                Out,
                Quit,
            }

            /// The entry points of a door.
            #[derive(Copy, Clone, Eq, PartialEq, Debug)]
            pub(crate) enum Entry {
                /// Goes to `Opened` with an effect that fails.
                Broken,
                /// Goes to `Closed`.
                Shut,
                /// Goes to `Opened`.
                Open,
            }

            /// A door. Its fields select what its functions do. The completion
            /// function of `Closed` fails, seals the door or ends the machine,
            /// and it leaves the door as it is if no flag is set. If `leaves`
            /// is set, `Jam` and the completion function of `Opened` go to the
            /// exit point. The effect of that transition fails if `jams` is
            /// also set. If `quits` is set, the completion function of
            /// `Opened` and the recovery target `Recovery::Leave` go to the
            /// exit point `Quit`.
            #[derive(Default, Debug)]
            pub(crate) struct Door {
                pub(crate) fail_entry: bool,
                pub(crate) fail_completion: bool,
                pub(crate) seals: bool,
                pub(crate) halts: bool,
                pub(crate) leaves: bool,
                pub(crate) jams: bool,
                pub(crate) quits: bool,
                pub(crate) recovery: Recovery,
                /// The error that the recovery function received last.
                pub(crate) seen: Option<Fault>,
            }

            #[state_machine(
                initial = State::Closed,
                event = event: Input,
                context = trace: Trace,
                effect = &'static str,
                error = Fault,
                recovery = recover,
                exit_point = Exit,
                entry_point = Entry,
                visibility = pub(crate),
                derive(Copy, Clone, Eq, PartialEq, Debug),
            )]
            impl Door {
                #[state(entry = closed_entry, exit = closed_exit, completion = closed_completion)]
                $($child)? fn closed(
                    &self,
                    trace: &mut Trace,
                    event: &Input,
                ) -> Result<Outcome<Self>, Fault> {
                    trace.push("closed.event");

                    match event {
                        Input::Open(_) => Ok(Transition(State::Opened.into()).with("open")),
                        Input::Jam(_) if self.leaves => {
                            let effect = if self.jams { "fail" } else { "leave" };

                            Ok(Transition(Target::exit(Exit::Out)).with(effect))
                        }
                        Input::Jam(_) => Ok(Transition(State::Opened.into()).with("fail")),
                        Input::Halt(_) => Ok(Transition(Target::terminate()).with("halt")),
                        Input::Close(_) => Ok(Unhandled),
                    }
                }

                #[state(entry = opened_entry, exit = opened_exit, completion = opened_completion)]
                fn opened(trace: &mut Trace, event: &Input) -> Outcome<Self> {
                    trace.push("opened.event");

                    match event {
                        Input::Close(_) => Transition(State::Closed.into()).with("close"),
                        Input::Open(_) => Handled,
                        _ => Unhandled,
                    }
                }

                #[final_state]
                fn sealed() {}

                #[entry_point]
                fn enter(entry: Entry) -> Target<Self> {
                    match entry {
                        Entry::Broken => Target::state(State::Opened).with("fail"),
                        Entry::Shut => Target::state(State::Closed).with("door.shut"),
                        Entry::Open => Target::state(State::Opened).with("door.open"),
                    }
                }

                fn closed_entry(&self, trace: &mut Trace) -> Result<(), Fault> {
                    trace.push("closed.entry");

                    match self.fail_entry {
                        true => Err(Fault::Entry),
                        false => Ok(()),
                    }
                }

                fn closed_exit(trace: &mut Trace) {
                    trace.push("closed.exit");
                }

                fn closed_completion(&self, trace: &mut Trace) -> Result<Outcome<Self>, Fault> {
                    if !(self.fail_completion || self.seals || self.halts) {
                        return Ok(Unhandled);
                    }

                    trace.push("closed.completion");

                    if self.fail_completion {
                        return Err(Fault::Completion);
                    }

                    Ok(match self.halts {
                        true => Transition(Target::terminate()).with("halt"),
                        false => Transition(State::Sealed.into()).with("seal"),
                    })
                }

                fn opened_entry(trace: &mut Trace) {
                    trace.push("opened.entry");
                }

                fn opened_exit(trace: &mut Trace) {
                    trace.push("opened.exit");
                }

                fn opened_completion(&self, trace: &mut Trace) -> Outcome<Self> {
                    if !(self.leaves || self.quits) {
                        return Unhandled;
                    }

                    trace.push("opened.completion");

                    let effect = if self.jams { "fail" } else { "leave" };
                    let exit = if self.quits { Exit::Quit } else { Exit::Out };

                    Transition(Target::exit(exit).with(effect))
                }

                #[effect]
                fn apply(trace: &mut Trace, effect: &'static str) -> Result<(), Fault> {
                    trace.push(effect);

                    match effect {
                        "fail" => Err(Fault::Effect),
                        _ => Ok(()),
                    }
                }

                fn recover(&mut self, trace: &mut Trace, fault: &Fault) -> Target<Self> {
                    trace.push("door.recovery");
                    self.seen = Some(*fault);

                    match self.recovery {
                        Recovery::Closed => State::Closed.into(),
                        Recovery::Sealed => State::Sealed.into(),
                        Recovery::Terminate => Target::terminate(),
                        Recovery::Leave => {
                            let exit = if self.quits { Exit::Quit } else { Exit::Out };

                            Target::exit(exit).with("door.out")
                        }
                    }
                }
            }
        }

        /// A child without a recovery function.
        pub(crate) mod hatch {
            use sotu::prelude::*;

            use super::signal::{Jam, Trace};

            /// The events of a hatch.
            #[derive(Eq, PartialEq, Debug, Event)]
            pub(crate) enum Input {
                Jam(Jam),
            }

            /// The error of a hatch.
            #[derive(Copy, Clone, Eq, PartialEq, Debug)]
            pub(crate) enum Fault {
                Effect,
            }

            /// A hatch.
            #[derive(Default, Debug)]
            pub(crate) struct Hatch;

            #[state_machine(
                initial = State::Shut,
                event = event: Input,
                context = trace: Trace,
                effect = &'static str,
                error = Fault,
                visibility = pub(crate),
                derive(Copy, Clone, Eq, PartialEq, Debug),
            )]
            impl Hatch {
                #[state(exit = shut_exit)]
                $($child)? fn shut(trace: &mut Trace, event: &Input) -> Result<Outcome<Self>, Fault> {
                    trace.push("shut.event");

                    match event {
                        Input::Jam(_) => Ok(Transition(State::Ajar.into()).with("fail")),
                    }
                }

                #[state]
                fn ajar() -> Outcome<Self> {
                    Unhandled
                }

                fn shut_exit(trace: &mut Trace) {
                    trace.push("shut.exit");
                }

                #[effect]
                fn apply(trace: &mut Trace, effect: &'static str) -> Result<(), Fault> {
                    trace.push(effect);

                    match effect {
                        "fail" => Err(Fault::Effect),
                        _ => Ok(()),
                    }
                }
            }
        }

        /// A parent that recovers. It runs a door in `Loading` and a hatch in
        /// `Draining`, and its entry point goes to `Loading`.
        pub(crate) mod washer {
            use sotu::prelude::*;

            use super::door::{self, Door};
            use super::hatch::{self, Hatch};
            use super::signal::{Close, Command, Halt, Jam, Open, Trace};

            /// The events of the washer: its own commands and each event of
            /// the door and of the hatch.
            #[derive(Eq, PartialEq, Debug, Event)]
            pub(crate) enum Input {
                Command(Command),
                Open(Open),
                Close(Close),
                Jam(Jam),
                Halt(Halt),
            }

            /// The error of the washer. It holds the error of a child.
            #[derive(Copy, Clone, Eq, PartialEq, Debug)]
            pub(crate) enum Error {
                Door(door::Fault),
                Hatch(hatch::Fault),
                /// The exit behavior of `Loading` failed.
                Loading,
            }

            impl From<door::Fault> for Error {
                fn from(fault: door::Fault) -> Self {
                    Self::Door(fault)
                }
            }

            impl From<hatch::Fault> for Error {
                fn from(fault: hatch::Fault) -> Self {
                    Self::Hatch(fault)
                }
            }

            /// The entry points of the washer.
            #[derive(Copy, Clone, Eq, PartialEq, Debug)]
            pub(crate) enum Entry {
                Load,
            }

            /// The exit point of the washer.
            #[derive(Copy, Clone, Eq, PartialEq, Debug)]
            pub(crate) enum Exit {
                Unloaded,
            }

            /// A washer that owns one child for each submachine state. If
            /// `gives_up` is set, its recovery function enters `Loading` through
            /// the entry point `Open` of the door. If `sticks` is set, the exit
            /// behavior of `Loading` fails.
            #[derive(Default, Debug)]
            pub(crate) struct Washer {
                pub(crate) door: sotu::Submachine<Door>,
                pub(crate) hatch: sotu::Submachine<Hatch>,
                pub(crate) gives_up: bool,
                pub(crate) sticks: bool,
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
                entry_point = Entry,
                exit_point = Exit,
                visibility = pub(crate),
                derive(Clone, Eq, PartialEq, Debug),
            )]
            impl Washer {
                #[state(entry = idle_entry, exit = idle_exit)]
                $($parent)? fn idle(trace: &mut Trace, event: &Input) -> Outcome<Self> {
                    trace.push("idle.event");

                    match event {
                        Input::Command(Command::Load) => {
                            Transition(State::Loading.into()).with("load")
                        }
                        Input::Command(Command::Fill) => Transition(State::loading()).with("fill"),
                        Input::Command(Command::Reload) => {
                            Transition(State::loading_via(door::Entry::Shut)).with("reload")
                        }
                        Input::Command(Command::Drain) => {
                            Transition(State::draining()).with("drain")
                        }
                        Input::Command(Command::Recall) => {
                            Transition(Target::history(CompositeState::Tub)).with("recall")
                        }
                        _ => Unhandled,
                    }
                }

                #[composite_state(initial = State::loading(), history = deep)]
                fn tub() -> Outcome<Self> {
                    Unhandled
                }

                #[submachine_state(
                    machine = Door,
                    field = door,
                    parent = tub,
                    entry = loading_entry,
                    exit = loading_exit,
                    completion = loading_completion,
                    exit_point = depart,
                )]
                fn loading(trace: &mut Trace, event: &Input) -> Outcome<Self> {
                    trace.push("loading.event");

                    match event {
                        Input::Command(Command::Rinse) => Handled,
                        Input::Command(Command::Stop) => Transition(State::Idle.into()).with("stop"),
                        Input::Command(Command::Restart) => {
                            LocalTransition(State::Idle.into()).with("restart")
                        }
                        _ => Unhandled,
                    }
                }

                #[submachine_state(machine = Hatch, field = hatch)]
                fn draining(trace: &mut Trace, event: &Input) -> Outcome<Self> {
                    trace.push("draining.event");

                    match event {
                        Input::Command(Command::Stop) => Transition(State::Idle.into()).with("stop"),
                        _ => Unhandled,
                    }
                }

                #[entry_point]
                fn enter(entry: Entry) -> Target<Self> {
                    match entry {
                        Entry::Load => {
                            State::loading_via(door::Entry::Broken).with("washer.load")
                        }
                    }
                }

                fn depart(point: door::Exit) -> Target<Self> {
                    match point {
                        door::Exit::Out => Target::from(State::Idle).with("depart"),
                        door::Exit::Quit => Target::exit(Exit::Unloaded).with("unload"),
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

                fn loading_exit(&mut self, trace: &mut Trace) -> Result<(), Error> {
                    trace.push("loading.exit");

                    match self.sticks {
                        true => Err(Error::Loading),
                        false => Ok(()),
                    }
                }

                fn loading_completion(trace: &mut Trace) -> Outcome<Self> {
                    trace.push("loading.completion");

                    Transition(State::Idle.into()).with("loading.completed")
                }

                #[effect]
                fn apply(trace: &mut Trace, effect: &'static str) {
                    trace.push(effect);
                }

                fn recover(&mut self, trace: &mut Trace, error: &Error) -> Target<Self> {
                    trace.push("washer.recovery");
                    self.seen = Some(*error);

                    match self.gives_up {
                        true => State::loading_via(door::Entry::Open).into(),
                        false => State::Idle.into(),
                    }
                }
            }
        }

        /// A parent that has no recovery function.
        pub(crate) mod dryer {
            use sotu::prelude::*;

            use super::hatch::{self, Hatch};
            use super::signal::{Command, Jam, Trace};

            /// The events of the dryer.
            #[derive(Eq, PartialEq, Debug, Event)]
            pub(crate) enum Input {
                Command(Command),
                Jam(Jam),
            }

            /// The error of the dryer.
            #[derive(Copy, Clone, Eq, PartialEq, Debug)]
            pub(crate) enum Error {
                Hatch(hatch::Fault),
            }

            impl From<hatch::Fault> for Error {
                fn from(fault: hatch::Fault) -> Self {
                    Self::Hatch(fault)
                }
            }

            /// A dryer that owns one hatch.
            #[derive(Default, Debug)]
            pub(crate) struct Dryer {
                pub(crate) hatch: sotu::Submachine<Hatch>,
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
            impl Dryer {
                #[state]
                $($parent)? fn idle(trace: &mut Trace, event: &Input) -> Outcome<Self> {
                    trace.push("idle.event");

                    match event {
                        Input::Command(Command::Drain) => Transition(State::venting()).with("vent"),
                        _ => Unhandled,
                    }
                }

                #[submachine_state(machine = Hatch, field = hatch)]
                fn venting() -> Outcome<Self> {
                    Unhandled
                }

                #[effect]
                fn apply(trace: &mut Trace, effect: &'static str) {
                    trace.push(effect);
                }
            }
        }

        /// A parent with a recovery function that runs a washer and a dryer in
        /// submachine states, so that its events and failures cross two
        /// boundaries.
        pub(crate) mod laundry {
            use sotu::prelude::*;

            use super::dryer::{self, Dryer};
            use super::signal::{Close, Command, Halt, Jam, Open, Trace};
            use super::washer::{self, Washer};

            /// The events of the laundry: the events of the washer and of the
            /// dryer.
            #[derive(Eq, PartialEq, Debug, Event)]
            pub(crate) enum Input {
                Command(Command),
                Open(Open),
                Close(Close),
                Jam(Jam),
                Halt(Halt),
            }

            /// The error of the laundry. It holds the error of a child.
            #[derive(Copy, Clone, Eq, PartialEq, Debug)]
            pub(crate) enum Error {
                Washer(washer::Error),
                Dryer(dryer::Error),
            }

            impl From<washer::Error> for Error {
                fn from(error: washer::Error) -> Self {
                    Self::Washer(error)
                }
            }

            impl From<dryer::Error> for Error {
                fn from(error: dryer::Error) -> Self {
                    Self::Dryer(error)
                }
            }

            /// A laundry that owns a washer and a dryer.
            #[derive(Default, Debug)]
            pub(crate) struct Laundry {
                pub(crate) washer: sotu::Submachine<Washer>,
                pub(crate) dryer: sotu::Submachine<Dryer>,
                /// The error that the recovery function received last.
                pub(crate) seen: Option<Error>,
            }

            #[state_machine(
                initial = State::washing(),
                event = event: Input,
                context = trace: Trace,
                effect = &'static str,
                error = Error,
                recovery = recover,
                visibility = pub(crate),
                derive(Clone, Eq, PartialEq, Debug),
            )]
            impl Laundry {
                #[composite_state(initial = State::washing(), entry = cellar_entry, exit = cellar_exit)]
                $($parent)? fn cellar(trace: &mut Trace) -> Outcome<Self> {
                    trace.push("cellar.event");

                    Unhandled
                }

                #[submachine_state(
                    machine = Washer,
                    field = washer,
                    parent = cellar,
                    entry = washing_entry,
                    exit = washing_exit,
                    exit_point = land,
                )]
                $($parent)? fn washing(trace: &mut Trace, event: &Input) -> Outcome<Self> {
                    trace.push("washing.event");

                    match event {
                        Input::Command(Command::Drain | Command::Stop) => {
                            Transition(State::Resting.into()).with("rest")
                        }
                        _ => Unhandled,
                    }
                }

                #[submachine_state(machine = Dryer, field = dryer)]
                fn drying() -> Outcome<Self> {
                    Unhandled
                }

                #[state(entry = resting_entry)]
                $($parent)? fn resting(trace: &mut Trace, event: &Input) -> Outcome<Self> {
                    trace.push("resting.event");

                    match event {
                        Input::Command(Command::Drain) => {
                            Transition(State::drying()).with("dry")
                        }
                        Input::Command(Command::Load) => {
                            Transition(State::washing_via(washer::Entry::Load)).with("launder")
                        }
                        Input::Command(Command::Recall) => {
                            Transition(State::washing()).with("rewash")
                        }
                        _ => Unhandled,
                    }
                }

                fn land(_point: washer::Exit) -> Target<Self> {
                    Target::from(State::Resting).with("land")
                }

                fn cellar_entry(trace: &mut Trace) {
                    trace.push("cellar.entry");
                }

                fn cellar_exit(trace: &mut Trace) {
                    trace.push("cellar.exit");
                }

                fn washing_entry(trace: &mut Trace) {
                    trace.push("washing.entry");
                }

                fn washing_exit(trace: &mut Trace) {
                    trace.push("washing.exit");
                }

                fn resting_entry(trace: &mut Trace) {
                    trace.push("resting.entry");
                }

                #[effect]
                fn apply(trace: &mut Trace, effect: &'static str) {
                    trace.push(effect);
                }

                fn recover(&mut self, trace: &mut Trace, error: &Error) -> Target<Self> {
                    trace.push("laundry.recovery");
                    self.seen = Some(*error);

                    State::Resting.into()
                }
            }
        }
    };
}
