//! The child machine of the submachine state in the fixture.
//!
//! ```plain
//! initial: Hall
//!
//! Hall
//!   Room
//!     Leaf
//!     Relay
//!     Switch
//! ```
//!
//! `Leaf` goes to the exit point `Done` on `Go` and to the exit point `Abort` on
//! `Abort`. On `Leave` it goes to the exit point that the event carries. On
//! `Branch` it goes to a choice in `Room`, and the choice returns the exit
//! point that the field `pick` names.
//!
//! `Leaf` goes to `Relay` on `Relay` and to `Switch` on `Switch`. The completion
//! function of `Relay` answers the exit point that the field `relay` names. The
//! completion function of `Switch` answers the choice in `Room`.
//!
//! The field `fault` of the machine makes one behavior fail.

use sotu::blocking::Behavior;
use sotu::prelude::*;
use sotu::{CompositeNode, EventMap, HistoryKind, StateKind, StateNode};

use crate::Log;

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Event {
    Go,
    Abort,
    /// A transition from the leaf to the exit point in the event.
    Leave(Exit),
    Branch,
    /// A transition from the leaf to itself, which the child runs without its
    /// parent.
    Restart,
    /// A transition from the leaf to `Relay`, whose completion function
    /// answers an exit point.
    Relay,
    /// A transition from the leaf to `Switch`, whose completion function
    /// answers a choice.
    Switch,
}

/// The event map of a submachine state whose parent uses the event type of the
/// child.
pub struct Same;

impl<E> EventMap<E, E> for Same {
    fn project(event: E) -> Result<E, E> {
        Ok(event)
    }

    fn embed(event: E) -> E {
        event
    }
}

#[derive(Default, Copy, Clone, Eq, PartialEq, Debug)]
pub enum Exit {
    #[default]
    Done,
    Abort,
    /// The parent continues in the submachine state itself.
    Again,
    /// The parent continues through its own exit point `Out`.
    Quit,
    /// The parent continues in the terminate pseudostate.
    Halt,
    /// The parent continues through its own exit point `Down`.
    Sink,
    /// The parent continues in a choice.
    Decide,
}

impl Exit {
    /// Returns the effect that the transition to the exit point carries.
    pub const fn effect(self) -> &'static str {
        match self {
            Self::Done => "leaver.go",
            Self::Abort => "leaver.abort",
            Self::Again => "leaver.again",
            Self::Quit => "leaver.quit",
            Self::Halt => "leaver.halt",
            Self::Sink => "leaver.sink",
            Self::Decide => "leaver.decide",
        }
    }
}

/// The error type of the machine. It differs from the error type of each
/// parent.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Error {
    /// The exit behavior of the leaf failed.
    LeafExit,
    /// The effect function failed.
    Effect,
}

/// The behavior of the machine that fails.
#[derive(Default, Copy, Clone, Eq, PartialEq, Debug)]
pub enum Fault {
    #[default]
    None,
    /// The exit behavior of the leaf returns [`Error::LeafExit`].
    LeafExit,
    /// The effect function returns [`Error::Effect`].
    Effect,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum State {
    Leaf,
    Relay,
    Switch,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Composite {
    Hall,
    Room,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Choice {
    Pick,
}

#[derive(Default, Debug)]
pub struct Leaver {
    pub fault: Fault,
    /// The exit point that the choice `Pick` returns.
    pub pick: Exit,
    /// The exit point that the completion function of `Relay` answers.
    pub relay: Exit,
    /// If `true`, the recovery function names the exit point `Done` as the
    /// target.
    pub recovers_to_exit_point: bool,
    /// If `true`, and `recovers_to_exit_point` is not, the recovery function
    /// names the initial state of the machine as the target.
    pub recovers_inside: bool,
}

impl Machine for Leaver {
    type State = State;
    type CompositeState = Composite;
    type Choice = Choice;
    type SubmachineEntry = Never;
    type History = ();
    type Event = Event;
    type Context<'ctx, 'data: 'ctx> = Log;
    type Effect = &'static str;
    type Error = Error;
    type EntryPoint = Never;
    type ExitPoint = Exit;

    fn initial() -> Target<Self> {
        Target::composite(Composite::Hall)
    }

    fn entry_point(entry_point: Never) -> Target<Self> {
        match entry_point {}
    }

    fn choice_parent(choice: &Choice) -> Option<Composite> {
        match choice {
            Choice::Pick => Some(Composite::Room),
        }
    }
}

impl StateNode<Leaver> for State {
    fn parent(&self) -> Option<Composite> {
        Some(Composite::Room)
    }

    fn kind(&self) -> StateKind {
        StateKind::Simple
    }
}

impl CompositeNode<Leaver> for Composite {
    fn parent(self) -> Option<Self> {
        match self {
            Self::Hall => None,
            Self::Room => Some(Self::Hall),
        }
    }

    fn initial(self) -> Target<Leaver> {
        match self {
            Self::Hall => Target::composite(Self::Room),
            Self::Room => Target::state(State::Leaf),
        }
    }

    fn history(self) -> Option<HistoryKind> {
        None
    }

    fn history_default(self) -> Option<Target<Leaver>> {
        None
    }
}

impl Behavior for Leaver {
    fn state_event(
        &mut self,
        state: &mut State,
        event: &Event,
        context: &mut Log,
    ) -> Result<Outcome<Self>, Error> {
        match state {
            State::Leaf => context.push("leaf.event"),
            State::Relay => context.push("relay.event"),
            State::Switch => context.push("switch.event"),
        }

        if !matches!(state, State::Leaf) {
            return Ok(Unhandled);
        }

        Ok(match event {
            Event::Go => Transition(Target::exit(Exit::Done).with("leaver.go")),
            Event::Abort => Transition(Target::exit(Exit::Abort).with("leaver.abort")),
            Event::Leave(exit) => Transition(Target::exit(*exit).with(exit.effect())),
            Event::Branch => Transition(Target::choice(Choice::Pick)),
            Event::Restart => Transition(Target::state(State::Leaf)),
            Event::Relay => Transition(Target::state(State::Relay)),
            Event::Switch => Transition(Target::state(State::Switch)),
        })
    }

    fn composite_event(
        &mut self,
        _composite: Composite,
        _event: &Event,
        _context: &mut Log,
    ) -> Result<Outcome<Self>, Error> {
        Ok(Unhandled)
    }

    fn state_entry(&mut self, state: &mut State, context: &mut Log) -> Result<(), Error> {
        context.push(match state {
            State::Leaf => "leaf.entry",
            State::Relay => "relay.entry",
            State::Switch => "switch.entry",
        });

        Ok(())
    }

    fn state_completion(
        &mut self,
        state: &mut State,
        context: &mut Log,
    ) -> Result<Outcome<Self>, Error> {
        Ok(match state {
            State::Leaf => Unhandled,
            State::Relay => {
                context.push("relay.completion");

                Transition(Target::exit(self.relay).with(self.relay.effect()))
            }
            State::Switch => {
                context.push("switch.completion");

                Transition(Target::choice(Choice::Pick))
            }
        })
    }

    fn composite_entry(&mut self, composite: Composite, context: &mut Log) -> Result<(), Error> {
        context.push(match composite {
            Composite::Hall => "hall.entry",
            Composite::Room => "room.entry",
        });

        Ok(())
    }

    fn state_exit(&mut self, state: &mut State, context: &mut Log) -> Result<(), Error> {
        context.push(match state {
            State::Leaf => "leaf.exit",
            State::Relay => "relay.exit",
            State::Switch => "switch.exit",
        });

        match self.fault {
            Fault::LeafExit if matches!(state, State::Leaf) => Err(Error::LeafExit),
            Fault::None | Fault::LeafExit | Fault::Effect => Ok(()),
        }
    }

    fn composite_exit(&mut self, composite: Composite, context: &mut Log) -> Result<(), Error> {
        context.push(match composite {
            Composite::Hall => "hall.exit",
            Composite::Room => "room.exit",
        });

        Ok(())
    }

    fn effect(&mut self, effect: &'static str, context: &mut Log) -> Result<(), Error> {
        context.push(effect);

        match self.fault {
            Fault::Effect => Err(Error::Effect),
            Fault::None | Fault::LeafExit => Ok(()),
        }
    }

    fn recovery(&mut self, _error: &Error, _context: &mut Log) -> Option<Target<Self>> {
        match (self.recovers_to_exit_point, self.recovers_inside) {
            (true, _) => Some(Target::exit(Exit::Done).with("leaver.recovered")),
            (false, true) => Some(Target::composite(Composite::Hall)),
            (false, false) => None,
        }
    }

    fn choice(&mut self, choice: Choice, context: &mut Log) -> Result<Target<Self>, Error> {
        match choice {
            Choice::Pick => {
                context.push("leaver.choice");

                Ok(Target::exit(self.pick).with("leaver.picked"))
            }
        }
    }
}
