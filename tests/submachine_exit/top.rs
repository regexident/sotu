//! The machine with the submachine state in the fixture.
//!
//! ```plain
//! initial: Frame
//!
//! Frame
//!   Dock (submachine state of Leaver)
//! Landing
//! ```
//!
//! The machine is a root machine in some tests, and the child of a submachine
//! state of another machine in others. It has the exit points `Out` and `Down`.
//!
//! The continuation of `Dock` maps each exit point of the child to a target:
//!
//! - `Done` and `Abort` go to `Landing`, each with its own effect.
//! - `Again` goes to `Dock` itself.
//! - `Quit` goes to the exit point `Out` of this machine.
//! - `Sink` goes to the exit point `Down` of this machine.
//! - `Halt` goes to the terminate pseudostate.
//! - `Decide` goes to the choice `Decide` in `Frame`. The choice reads the field
//!   `decision`.

use sotu::blocking::Behavior;
use sotu::prelude::*;
use sotu::submachine::blocking::{self, Binding};
use sotu::submachine::{DispatchFailure, Dispatched, EnterFailure, Entered, Entrance};
use sotu::{CompositeNode, HistoryKind, StateKind, StateNode, Submachine};

use crate::Log;
use crate::leaver::{self, Leaver, Same};

pub use crate::leaver::Event;

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Exit {
    Out,
    Down,
}

/// What the choice `Decide` returns.
#[derive(Default, Copy, Clone, Eq, PartialEq, Debug)]
pub enum Decision {
    /// A transition to `Landing`.
    #[default]
    Land,
    /// A transition to `Dock` itself.
    Revisit,
    /// The choice fails.
    Fail,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Choice {
    Decide,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Error {
    Leaver(leaver::Error),
    /// The choice `Decide` failed.
    Choice,
    /// The exit behavior of `Dock` failed.
    DockExit,
    /// The effect function failed.
    Effect,
}

/// The behavior of the machine that fails.
#[derive(Default, Copy, Clone, Eq, PartialEq, Debug)]
pub enum Fault {
    #[default]
    None,
    /// The exit behavior of `Dock` returns [`Error::DockExit`].
    DockExit,
    /// The effect function returns [`Error::Effect`].
    Effect,
}

impl From<leaver::Error> for Error {
    fn from(error: leaver::Error) -> Self {
        Self::Leaver(error)
    }
}

/// The target of `Target::submachine`: `Dock` by default.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Entry {
    Dock,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum State {
    Dock,
    Landing,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Composite {
    Frame,
}

#[derive(Default, Debug)]
pub struct Top {
    pub leaver: Submachine<Leaver>,
    pub decision: Decision,
    pub fault: Fault,
    /// If `true`, the recovery function names `Landing` as the target.
    pub recovers: bool,
}

impl Machine for Top {
    type State = State;
    type CompositeState = Composite;
    type Choice = Choice;
    type SubmachineEntry = Entry;
    type History = ();
    type Event = Event;
    type Context<'ctx, 'data: 'ctx> = Log;
    type Effect = &'static str;
    type Error = Error;
    type EntryPoint = Never;
    type ExitPoint = Exit;

    fn initial() -> Target<Self> {
        Target::composite(Composite::Frame)
    }

    fn entry_point(entry_point: Never) -> Target<Self> {
        match entry_point {}
    }

    fn choice_parent(choice: &Choice) -> Option<Composite> {
        match choice {
            Choice::Decide => Some(Composite::Frame),
        }
    }

    fn submachine_parent(entry: &Entry) -> Option<Composite> {
        match entry {
            Entry::Dock => Some(Composite::Frame),
        }
    }

    fn discard_submachine(&mut self, state: &State) {
        if state == &State::Dock {
            Submachine::discard(&mut self.leaver);
        }
    }

    fn reset_submachines(&mut self) {
        Submachine::reset(&mut self.leaver);
    }
}

impl StateNode<Top> for State {
    fn parent(&self) -> Option<Composite> {
        match self {
            Self::Dock => Some(Composite::Frame),
            Self::Landing => None,
        }
    }

    fn kind(&self) -> StateKind {
        match self {
            Self::Dock => StateKind::Submachine,
            Self::Landing => StateKind::Simple,
        }
    }
}

impl CompositeNode<Top> for Composite {
    fn parent(self) -> Option<Self> {
        None
    }

    fn initial(self) -> Target<Top> {
        Target::state(State::Dock)
    }

    fn history(self) -> Option<HistoryKind> {
        None
    }

    fn history_default(self) -> Option<Target<Top>> {
        None
    }
}

pub struct Dock;

impl Binding<Top> for Dock {
    type Child = Leaver;
    type Events = Same;

    fn submachine(parent: &Top) -> &Submachine<Leaver> {
        &parent.leaver
    }

    fn submachine_mut(parent: &mut Top) -> &mut Submachine<Leaver> {
        &mut parent.leaver
    }

    fn context<'a, 'ctx, 'data: 'ctx>(context: &'a mut Log) -> &'a mut Log {
        context
    }

    fn exit_point(exit_point: leaver::Exit) -> Target<Top> {
        match exit_point {
            leaver::Exit::Done => Target::state(State::Landing).with("top.landing"),
            leaver::Exit::Abort => Target::state(State::Landing).with("top.aborted"),
            leaver::Exit::Again => Target::submachine(Entry::Dock).with("top.revisit"),
            leaver::Exit::Quit => Target::exit(Exit::Out).with("top.leave"),
            leaver::Exit::Halt => Target::terminate().with("top.terminate"),
            leaver::Exit::Sink => Target::exit(Exit::Down).with("top.sink"),
            leaver::Exit::Decide => Target::choice(Choice::Decide),
        }
    }

    fn entry(_parent: &mut Top, context: &mut Log) -> Result<(), Error> {
        context.push("dock.entry");

        Ok(())
    }

    fn exit(parent: &mut Top, context: &mut Log) -> Result<(), Error> {
        context.push("dock.exit");

        match parent.fault {
            Fault::DockExit => Err(Error::DockExit),
            Fault::None | Fault::Effect => Ok(()),
        }
    }
}

impl Behavior for Top {
    fn state_event(
        &mut self,
        state: &mut State,
        _event: &Event,
        context: &mut Log,
    ) -> Result<Outcome<Self>, Error> {
        Ok(match state {
            State::Dock => {
                context.push("dock.event");

                Unhandled
            }
            State::Landing => Unhandled,
        })
    }

    fn state_entry(&mut self, state: &mut State, context: &mut Log) -> Result<(), Error> {
        if matches!(state, State::Landing) {
            context.push("landing.entry");
        }

        Ok(())
    }

    fn composite_event(
        &mut self,
        _composite: Composite,
        _event: &Event,
        context: &mut Log,
    ) -> Result<Outcome<Self>, Error> {
        context.push("frame.event");

        Ok(Unhandled)
    }

    fn composite_entry(&mut self, _composite: Composite, context: &mut Log) -> Result<(), Error> {
        context.push("frame.entry");

        Ok(())
    }

    fn composite_exit(&mut self, _composite: Composite, context: &mut Log) -> Result<(), Error> {
        context.push("frame.exit");

        Ok(())
    }

    fn effect(&mut self, effect: &'static str, context: &mut Log) -> Result<(), Error> {
        context.push(effect);

        match self.fault {
            Fault::Effect => Err(Error::Effect),
            Fault::None | Fault::DockExit => Ok(()),
        }
    }

    fn recovery(&mut self, _error: &Error, _context: &mut Log) -> Option<Target<Self>> {
        self.recovers.then(|| Target::state(State::Landing))
    }

    fn choice(&mut self, choice: Choice, context: &mut Log) -> Result<Target<Self>, Error> {
        match choice {
            Choice::Decide => {
                context.push("top.choice");

                match self.decision {
                    Decision::Land => Ok(Target::state(State::Landing).with("top.decided")),
                    Decision::Revisit => Ok(Target::submachine(Entry::Dock).with("top.decided")),
                    Decision::Fail => Err(Error::Choice),
                }
            }
        }
    }

    fn submachine_dispatch(
        &mut self,
        state: &State,
        event: Event,
        context: &mut Log,
    ) -> Result<Dispatched<Self>, DispatchFailure<Self>> {
        match state {
            State::Dock => blocking::dispatch::<Dock, _>(self, event, context),
            State::Landing => Ok(Dispatched::Unhandled(event)),
        }
    }

    fn submachine_enter(
        &mut self,
        entrance: Entrance<Self>,
        context: &mut Log,
    ) -> Result<Entered<Self>, EnterFailure<Self>> {
        match entrance {
            Entrance::State(State::Dock) | Entrance::Entry(Entry::Dock) => {
                blocking::enter::<Dock, _>(self, State::Dock, None, context)
            }
            Entrance::State(state @ State::Landing) => Ok(Entered::State(state)),
        }
    }

    fn submachine_exit(&mut self, state: &State, context: &mut Log) -> Result<(), Error> {
        match state {
            State::Dock => blocking::exit::<Dock, _>(self, context),
            State::Landing => Ok(()),
        }
    }

    fn submachine_completed(&self, _state: &State) -> bool {
        false
    }
}
