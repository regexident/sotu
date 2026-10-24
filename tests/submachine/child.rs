//! The child machine of the submachine states in the parent fixture.
//!
//! ```plain
//! initial: history of Region (default: Leaf), effect "child.initial"
//!
//! Region (shallow history)
//!   Leaf
//!   Side
//! Idle
//! Done (final)
//! ```
//!
//! Every behavior writes its name to the context, so a test reads the whole
//! trace of a step.

use sotu::blocking::Behavior;
use sotu::prelude::*;
use sotu::{CompositeNode, HistoryKind, HistoryStore, StateKind, StateNode};

/// The node that handles a [`Input::Winner`] event. Every other node of the
/// path of the event runs its handler and answers `Unhandled`.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Who {
    Leaf,
    Region,
    Dock,
    Group,
}

#[derive(Eq, PartialEq, Debug)]
pub enum Input {
    /// Handled by every node that handles events: the nearest one wins.
    Common,
    /// Handled by the node that `Who` names.
    Winner(Who),
    /// Answered with a transition by `Leaf` and by `Region`.
    Conflict,
    /// `Leaf` goes to `Side`.
    Step,
    /// `Leaf` goes to `Done`.
    Finish,
    /// `Leaf` goes to the terminate pseudostate.
    Stop,
    /// `Leaf` defers the event.
    Wait(u32),
    /// The handler of `Leaf` fails.
    Boom,
    /// `Leaf` goes to `Side`, and the effect fails.
    Break,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Error {
    Handler,
    Effect,
    Entry,
    Exit,
    Completion,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum State {
    Leaf,
    Side,
    Idle,
    Done,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Composite {
    Region,
}

/// The history of the child: the slot of `Region`.
#[derive(Default, Clone, Eq, PartialEq, Debug)]
pub struct History {
    pub region: Option<State>,
}

/// The data of a child. Each submachine state of the parent has its own value.
#[derive(Default, Debug)]
pub struct Child {
    /// `Leaf` completes into `Done` right after its entry.
    pub quick: bool,
    /// The child has a recovery function that enters `Idle`.
    pub recoverable: bool,
    /// The recovery function enters `Done` in place of `Idle`.
    pub recover_to_done: bool,
    /// The recovery function enters the terminate pseudostate.
    pub recover_to_terminate: bool,
    /// The completion function of `Leaf` goes to the terminate pseudostate.
    pub stop_on_completion: bool,
    /// The completion function of this state fails.
    pub fail_completion: Option<State>,
    /// The entry behavior of `Leaf` fails.
    pub fail_entry: bool,
    /// The exit behavior of `Leaf` fails.
    pub fail_exit: bool,
    /// The number of entries of `Leaf`.
    pub entered: u32,
}

impl Machine for Child {
    type State = State;
    type CompositeState = Composite;
    type Choice = Never;
    type SubmachineEntry = Never;
    type History = History;
    type Event = Input;
    type Context<'ctx, 'data: 'ctx> = Vec<&'static str>;
    type Effect = &'static str;
    type Error = Error;
    type EntryPoint = Never;
    type ExitPoint = Never;

    fn initial() -> Target<Self> {
        Target::history(Composite::Region).with("child.initial")
    }

    fn entry_point(entry_point: Never) -> Target<Self> {
        match entry_point {}
    }

    fn choice_parent(choice: &Never) -> Option<Composite> {
        match *choice {}
    }
}

impl StateNode<Child> for State {
    fn parent(&self) -> Option<Composite> {
        match self {
            Self::Leaf | Self::Side => Some(Composite::Region),
            Self::Idle | Self::Done => None,
        }
    }

    fn kind(&self) -> StateKind {
        match self {
            Self::Leaf | Self::Side | Self::Idle => StateKind::Simple,
            Self::Done => StateKind::Final,
        }
    }
}

impl CompositeNode<Child> for Composite {
    fn parent(self) -> Option<Self> {
        None
    }

    fn initial(self) -> Target<Child> {
        Target::state(State::Leaf)
    }

    fn history(self) -> Option<HistoryKind> {
        Some(HistoryKind::Shallow)
    }

    fn history_default(self) -> Option<Target<Child>> {
        Some(Target::state(State::Leaf))
    }
}

impl HistoryStore<Child> for History {
    fn record(&mut self, _composite: Composite, state: &State) {
        self.region = Some(*state);
    }

    fn take(&mut self, _composite: Composite) -> Option<State> {
        self.region.take()
    }
}

impl Behavior for Child {
    fn state_event(
        &mut self,
        state: &mut State,
        event: &Input,
        context: &mut Vec<&'static str>,
    ) -> Result<Outcome<Self>, Error> {
        Ok(match state {
            State::Leaf => {
                context.push("leaf.event");

                match event {
                    Input::Common | Input::Winner(Who::Leaf) => Handled,
                    Input::Conflict => {
                        Transition(Target::state(State::Side).with("child.conflict"))
                    }
                    Input::Step => Transition(Target::state(State::Side).with("child.step")),
                    Input::Finish => Transition(Target::state(State::Done).with("child.finish")),
                    Input::Stop => Transition(Target::terminate().with("child.stop")),
                    Input::Wait(_) => Defer,
                    Input::Boom => return Err(Error::Handler),
                    Input::Break => Transition(Target::state(State::Side).with("fail")),
                    Input::Winner(_) => Unhandled,
                }
            }
            State::Side => {
                context.push("side.event");

                Unhandled
            }
            State::Idle => {
                context.push("idle.event");

                Unhandled
            }
            State::Done => Unhandled,
        })
    }

    fn composite_event(
        &mut self,
        _composite: Composite,
        event: &Input,
        context: &mut Vec<&'static str>,
    ) -> Result<Outcome<Self>, Error> {
        context.push("region.event");

        Ok(match event {
            Input::Common | Input::Winner(Who::Region) => Handled,
            Input::Conflict => Transition(Target::state(State::Idle).with("region.conflict")),
            _ => Unhandled,
        })
    }

    fn state_entry(
        &mut self,
        state: &mut State,
        context: &mut Vec<&'static str>,
    ) -> Result<(), Error> {
        match state {
            State::Leaf => {
                context.push("leaf.entry");
                self.entered += 1;

                if self.fail_entry {
                    return Err(Error::Entry);
                }
            }
            State::Side => context.push("side.entry"),
            State::Idle => context.push("idle.entry"),
            State::Done => {}
        }

        Ok(())
    }

    fn composite_entry(
        &mut self,
        _composite: Composite,
        context: &mut Vec<&'static str>,
    ) -> Result<(), Error> {
        context.push("region.entry");

        Ok(())
    }

    fn state_exit(
        &mut self,
        state: &mut State,
        context: &mut Vec<&'static str>,
    ) -> Result<(), Error> {
        match state {
            State::Leaf => {
                context.push("leaf.exit");

                if self.fail_exit {
                    return Err(Error::Exit);
                }
            }
            State::Side => context.push("side.exit"),
            State::Idle => context.push("idle.exit"),
            State::Done => {}
        }

        Ok(())
    }

    fn composite_exit(
        &mut self,
        _composite: Composite,
        context: &mut Vec<&'static str>,
    ) -> Result<(), Error> {
        context.push("region.exit");

        Ok(())
    }

    fn state_completion(
        &mut self,
        state: &mut State,
        context: &mut Vec<&'static str>,
    ) -> Result<Outcome<Self>, Error> {
        if self.fail_completion == Some(*state) {
            context.push(match state {
                State::Leaf => "leaf.completion",
                _ => "side.completion",
            });

            return Err(Error::Completion);
        }

        if *state != State::Leaf || !(self.quick || self.stop_on_completion) {
            return Ok(Unhandled);
        }

        context.push("leaf.completion");

        Ok(Transition(match self.stop_on_completion {
            true => Target::terminate().with("child.stop"),
            false => Target::state(State::Done).with("child.finish"),
        }))
    }

    fn effect(
        &mut self,
        effect: &'static str,
        context: &mut Vec<&'static str>,
    ) -> Result<(), Error> {
        context.push(effect);

        match effect {
            "fail" => Err(Error::Effect),
            _ => Ok(()),
        }
    }

    fn choice(
        &mut self,
        choice: Never,
        _context: &mut Vec<&'static str>,
    ) -> Result<Target<Self>, Error> {
        match choice {}
    }

    fn recovery(
        &mut self,
        _error: &Error,
        context: &mut Vec<&'static str>,
    ) -> Option<Target<Self>> {
        if !self.recoverable {
            return None;
        }

        context.push("child.recovery");

        if self.recover_to_terminate {
            return Some(Target::terminate());
        }

        Some(Target::state(match self.recover_to_done {
            true => State::Done,
            false => State::Idle,
        }))
    }
}
