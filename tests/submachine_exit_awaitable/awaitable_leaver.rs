//! The awaitable child machine.
//!
//! The machine has the hierarchy and the behaviors of the blocking child of the
//! blocking fixture, and it shares its types. Each behavior writes its trace
//! entry as the blocking behavior does, and then suspends once.

use sotu::awaitable::Behavior;
use sotu::prelude::*;
use sotu::{CompositeNode, HistoryKind, StateKind, StateNode};

use crate::Log;
use crate::pending::suspend;

pub use crate::leaver::{Choice, Composite, Error, Event, Exit, Fault, Same, State};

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
    async fn state_event<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut State,
        event: &Event,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, Error> {
        match state {
            State::Leaf => context.push("leaf.event"),
            State::Relay => context.push("relay.event"),
            State::Switch => context.push("switch.event"),
        }
        suspend().await;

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

    async fn composite_event<'ctx, 'data: 'ctx>(
        &mut self,
        _composite: Composite,
        _event: &Event,
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, Error> {
        suspend().await;

        Ok(Unhandled)
    }

    async fn state_entry<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut State,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        context.push(match state {
            State::Leaf => "leaf.entry",
            State::Relay => "relay.entry",
            State::Switch => "switch.entry",
        });
        suspend().await;

        Ok(())
    }

    async fn state_completion<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut State,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, Error> {
        match state {
            State::Leaf => Ok(Unhandled),
            State::Relay => {
                context.push("relay.completion");
                suspend().await;

                Ok(Transition(
                    Target::exit(self.relay).with(self.relay.effect()),
                ))
            }
            State::Switch => {
                context.push("switch.completion");
                suspend().await;

                Ok(Transition(Target::choice(Choice::Pick)))
            }
        }
    }

    async fn composite_entry<'ctx, 'data: 'ctx>(
        &mut self,
        composite: Composite,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        context.push(match composite {
            Composite::Hall => "hall.entry",
            Composite::Room => "room.entry",
        });
        suspend().await;

        Ok(())
    }

    async fn state_exit<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut State,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        context.push(match state {
            State::Leaf => "leaf.exit",
            State::Relay => "relay.exit",
            State::Switch => "switch.exit",
        });
        suspend().await;

        match self.fault {
            Fault::LeafExit if matches!(state, State::Leaf) => Err(Error::LeafExit),
            Fault::None | Fault::LeafExit | Fault::Effect => Ok(()),
        }
    }

    async fn composite_exit<'ctx, 'data: 'ctx>(
        &mut self,
        composite: Composite,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        context.push(match composite {
            Composite::Hall => "hall.exit",
            Composite::Room => "room.exit",
        });
        suspend().await;

        Ok(())
    }

    async fn effect<'ctx, 'data: 'ctx>(
        &mut self,
        effect: &'static str,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        context.push(effect);
        suspend().await;

        match self.fault {
            Fault::Effect => Err(Error::Effect),
            Fault::None | Fault::LeafExit => Ok(()),
        }
    }

    async fn recovery<'ctx, 'data: 'ctx>(
        &mut self,
        _error: &Error,
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Option<Target<Self>> {
        suspend().await;

        match (self.recovers_to_exit_point, self.recovers_inside) {
            (true, _) => Some(Target::exit(Exit::Done).with("leaver.recovered")),
            (false, true) => Some(Target::composite(Composite::Hall)),
            (false, false) => None,
        }
    }

    async fn choice<'ctx, 'data: 'ctx>(
        &mut self,
        choice: Choice,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Target<Self>, Error> {
        match choice {
            Choice::Pick => {
                context.push("leaver.choice");
                suspend().await;

                Ok(Target::exit(self.pick).with("leaver.picked"))
            }
        }
    }
}
