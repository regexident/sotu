//! The parent of the pair.
//!
//! ```plain
//! initial: Idle
//!
//! Frame
//!   DockA (submachine state of Child)
//! Idle
//! ```
//!
//! `DockA` uses the event map `Probe`.

use sotu::blocking::Behavior;
use sotu::prelude::*;
use sotu::submachine::blocking::{self, Binding};
use sotu::submachine::{DispatchFailure, Dispatched, EnterFailure, Entered, Entrance};
use sotu::{CompositeNode, HistoryKind, Probe, StateKind, StateNode, Submachine};

use super::child::{Child, Event};
use crate::Trace;

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum State {
    Idle,
    DockA,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Composite {
    Frame,
}

/// The data of the parent. It owns one child for each submachine state.
#[derive(Default)]
pub struct Parent {
    pub dock_a: Submachine<Child>,
}

impl Machine for Parent {
    type State = State;
    type CompositeState = Composite;
    type Choice = Never;
    type SubmachineEntry = Never;
    type History = ();
    type Event = Event;
    type Context<'ctx, 'data: 'ctx> = Trace;
    type Effect = &'static str;
    type Error = Never;
    type EntryPoint = Never;
    type ExitPoint = Never;

    fn initial() -> Target<Self> {
        Target::state(State::Idle)
    }

    fn entry_point(entry_point: Never) -> Target<Self> {
        match entry_point {}
    }

    fn choice_parent(choice: &Never) -> Option<Composite> {
        match *choice {}
    }

    fn discard_submachine(&mut self, state: &State) {
        match state {
            State::DockA => self.dock_a.discard(),
            State::Idle => {}
        }
    }

    fn reset_submachines(&mut self) {
        Submachine::reset(&mut self.dock_a);
    }
}

impl StateNode<Parent> for State {
    fn parent(&self) -> Option<Composite> {
        match self {
            Self::Idle => None,
            Self::DockA => Some(Composite::Frame),
        }
    }

    fn kind(&self) -> StateKind {
        match self {
            Self::Idle => StateKind::Simple,
            Self::DockA => StateKind::Submachine,
        }
    }
}

impl CompositeNode<Parent> for Composite {
    fn parent(self) -> Option<Self> {
        None
    }

    fn initial(self) -> Target<Parent> {
        Target::state(State::DockA)
    }

    fn history(self) -> Option<HistoryKind> {
        None
    }

    fn history_default(self) -> Option<Target<Parent>> {
        None
    }
}

// MARK: Bindings

struct DockA;

impl Binding<Parent> for DockA {
    type Child = Child;
    type Events = Probe;

    fn submachine(parent: &Parent) -> &Submachine<Child> {
        &parent.dock_a
    }

    fn submachine_mut(parent: &mut Parent) -> &mut Submachine<Child> {
        &mut parent.dock_a
    }

    fn context<'a, 'ctx, 'data: 'ctx>(context: &'a mut Trace) -> &'a mut Trace {
        context
    }

    fn entry(_parent: &mut Parent, context: &mut Trace) -> Result<(), Never> {
        context.push("a.entry");

        Ok(())
    }

    fn exit(_parent: &mut Parent, context: &mut Trace) -> Result<(), Never> {
        context.push("a.exit");

        Ok(())
    }
}

// MARK: Behavior

impl Behavior for Parent {
    fn state_event(
        &mut self,
        state: &mut State,
        event: &Event,
        context: &mut Trace,
    ) -> Result<Outcome<Self>, Never> {
        Ok(match state {
            State::Idle => {
                context.push("idle.event");

                match event {
                    Event::ToA => Transition(Target::state(State::DockA).with("to_a")),
                    Event::Ping => Unhandled,
                }
            }
            State::DockA => {
                context.push("a.event");

                match event {
                    Event::Ping => Handled,
                    Event::ToA => Unhandled,
                }
            }
        })
    }

    fn composite_event(
        &mut self,
        _composite: Composite,
        _event: &Event,
        context: &mut Trace,
    ) -> Result<Outcome<Self>, Never> {
        context.push("frame.event");

        Ok(Unhandled)
    }

    fn state_entry(&mut self, state: &mut State, context: &mut Trace) -> Result<(), Never> {
        if *state == State::Idle {
            context.push("idle.entry");
        }

        Ok(())
    }

    fn composite_entry(&mut self, _composite: Composite, context: &mut Trace) -> Result<(), Never> {
        context.push("frame.entry");

        Ok(())
    }

    fn state_exit(&mut self, state: &mut State, context: &mut Trace) -> Result<(), Never> {
        if *state == State::Idle {
            context.push("idle.exit");
        }

        Ok(())
    }

    fn effect(&mut self, effect: &'static str, context: &mut Trace) -> Result<(), Never> {
        context.push(effect);

        Ok(())
    }

    fn choice(&mut self, choice: Never, _context: &mut Trace) -> Result<Target<Self>, Never> {
        match choice {}
    }

    fn submachine_dispatch(
        &mut self,
        state: &State,
        event: Event,
        context: &mut Trace,
    ) -> Result<Dispatched<Self>, DispatchFailure<Self>> {
        match state {
            State::DockA => blocking::dispatch::<DockA, _>(self, event, context),
            State::Idle => Ok(Dispatched::Unhandled(event)),
        }
    }

    fn submachine_enter(
        &mut self,
        entrance: Entrance<Self>,
        context: &mut Trace,
    ) -> Result<Entered<Self>, EnterFailure<Self>> {
        match entrance {
            Entrance::State(State::DockA) => {
                blocking::enter::<DockA, _>(self, State::DockA, None, context)
            }
            Entrance::State(state @ State::Idle) => Ok(Entered::State(state)),
        }
    }

    fn submachine_exit(&mut self, state: &State, context: &mut Trace) -> Result<(), Never> {
        match state {
            State::DockA => blocking::exit::<DockA, _>(self, context),
            State::Idle => Ok(()),
        }
    }

    fn submachine_completed(&self, state: &State) -> bool {
        match state {
            State::DockA => blocking::completed::<DockA, Self>(self),
            State::Idle => false,
        }
    }
}
