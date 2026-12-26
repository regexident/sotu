//! The parent of the pair.
//!
//! ```plain
//! initial: Idle
//!
//! Frame
//!   DockA (submachine state of Child, completes into Idle)
//! Idle
//! DockB (submachine state of Child)
//! ```
//!
//! `DockA` uses the event map `Probe`, and `DockB` uses the event map `MapB`
//! of the fixture. The continuation of each dock maps the exit point of the
//! child to `Idle`.
//!
//! The parent is generic over its child, and it can be the child itself. The
//! type `Parent<Parent<Child>>` has a submachine state inside a submachine
//! state without a third machine. The entry point `Point::Leaf` of the parent
//! goes to `DockA` through the same entry point of its child.

use sotu::blocking::Behavior;
use sotu::prelude::*;
use sotu::submachine::blocking::{self, Binding};
use sotu::submachine::{DispatchFailure, Dispatched, EnterFailure, Entered, Entrance};
use sotu::{CompositeNode, EventMap, HistoryKind, Probe, StateKind, StateNode, Submachine};

use super::child::{Child, Event, Exit, Point};
use crate::Trace;

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum State {
    Idle,
    DockA,
    DockB,
}

/// What a parent needs of the child of its submachine states. `Child` and
/// `Parent` implement it.
pub trait Docked:
    Behavior<Event = Event, Error = Never, EntryPoint = Point, ExitPoint = Exit>
{
    /// Returns the context of a parent as the context of this machine.
    fn context<'a, 'ctx, 'data: 'ctx>(context: &'a mut Trace)
    -> &'a mut Self::Context<'ctx, 'data>;
}

impl Docked for Child {
    fn context<'a, 'ctx, 'data: 'ctx>(context: &'a mut Trace) -> &'a mut Trace {
        context
    }
}

impl<C: Docked> Docked for Parent<C> {
    fn context<'a, 'ctx, 'data: 'ctx>(context: &'a mut Trace) -> &'a mut Trace {
        context
    }
}

/// The targets that enter a submachine state without a configuration of its
/// child.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Entry {
    /// `DockA`, through an entry point of the child if there is one.
    DockA(Option<Point>),
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Composite {
    Frame,
}

/// The data of the parent. It owns one child for each submachine state.
#[derive(Default)]
pub struct Parent<C: Docked> {
    pub dock_a: Submachine<C>,
    pub dock_b: Submachine<C>,
}

impl<C: Docked> Machine for Parent<C> {
    type State = State;
    type CompositeState = Composite;
    type Choice = Never;
    type SubmachineEntry = Entry;
    type History = ();
    type Event = Event;
    type Context<'ctx, 'data: 'ctx> = Trace;
    type Effect = &'static str;
    type Error = Never;
    type EntryPoint = Point;
    type ExitPoint = Exit;

    fn initial() -> Target<Self> {
        Target::state(State::Idle)
    }

    fn entry_point(entry_point: Point) -> Target<Self> {
        match entry_point {
            Point::Leaf => Target::submachine(Entry::DockA(Some(Point::Leaf))).with("parent.point"),
        }
    }

    fn choice_parent(choice: &Never) -> Option<Composite> {
        match *choice {}
    }

    fn submachine_parent(entry: &Entry) -> Option<Composite> {
        match entry {
            Entry::DockA(_) => Some(Composite::Frame),
        }
    }

    fn discard_submachine(&mut self, state: &State) {
        match state {
            State::DockA => self.dock_a.discard(),
            State::DockB => self.dock_b.discard(),
            State::Idle => {}
        }
    }

    fn reset_submachines(&mut self) {
        Submachine::reset(&mut self.dock_a);
        Submachine::reset(&mut self.dock_b);
    }
}

impl<C: Docked> StateNode<Parent<C>> for State {
    fn parent(&self) -> Option<Composite> {
        match self {
            Self::Idle | Self::DockB => None,
            Self::DockA => Some(Composite::Frame),
        }
    }

    fn kind(&self) -> StateKind {
        match self {
            Self::Idle => StateKind::Simple,
            Self::DockA | Self::DockB => StateKind::Submachine,
        }
    }
}

impl<C: Docked> CompositeNode<Parent<C>> for Composite {
    fn parent(self) -> Option<Self> {
        None
    }

    fn initial(self) -> Target<Parent<C>> {
        Target::state(State::DockA)
    }

    fn history(self) -> Option<HistoryKind> {
        None
    }

    fn history_default(self) -> Option<Target<Parent<C>>> {
        None
    }
}

// MARK: Bindings

/// The event map of `DockB`, which a parent writes in place of `Probe`. The
/// child receives `Ping` for `Poke`, and no other event.
struct MapB;

impl EventMap<Event, Event> for MapB {
    fn project(event: Event) -> Result<Event, Event> {
        match event {
            Event::Poke => Ok(Event::Ping),
            event => Err(event),
        }
    }

    fn embed(event: Event) -> Event {
        match event {
            Event::Ping => Event::Poke,
            event => event,
        }
    }
}

struct DockA;

impl<C: Docked> Binding<Parent<C>> for DockA {
    type Child = C;
    type Events = Probe;

    fn submachine(parent: &Parent<C>) -> &Submachine<C> {
        &parent.dock_a
    }

    fn submachine_mut(parent: &mut Parent<C>) -> &mut Submachine<C> {
        &mut parent.dock_a
    }

    fn context<'a, 'ctx, 'data: 'ctx>(context: &'a mut Trace) -> &'a mut C::Context<'ctx, 'data> {
        C::context(context)
    }

    fn exit_point(exit_point: Exit) -> Target<Parent<C>> {
        match exit_point {
            Exit::Out => Target::state(State::Idle).with("a.out"),
        }
    }

    fn entry(_parent: &mut Parent<C>, context: &mut Trace) -> Result<(), Never> {
        context.push("a.entry");

        Ok(())
    }

    fn exit(_parent: &mut Parent<C>, context: &mut Trace) -> Result<(), Never> {
        context.push("a.exit");

        Ok(())
    }
}

struct DockB;

impl<C: Docked> Binding<Parent<C>> for DockB {
    type Child = C;
    type Events = MapB;

    fn submachine(parent: &Parent<C>) -> &Submachine<C> {
        &parent.dock_b
    }

    fn submachine_mut(parent: &mut Parent<C>) -> &mut Submachine<C> {
        &mut parent.dock_b
    }

    fn context<'a, 'ctx, 'data: 'ctx>(context: &'a mut Trace) -> &'a mut C::Context<'ctx, 'data> {
        C::context(context)
    }

    fn exit_point(exit_point: Exit) -> Target<Parent<C>> {
        match exit_point {
            Exit::Out => Target::state(State::Idle).with("b.out"),
        }
    }
}

// MARK: Behavior

impl<C: Docked> Behavior for Parent<C> {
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
                    Event::ToB => Transition(Target::state(State::DockB).with("to_b")),
                    Event::ViaA => {
                        let entry = Entry::DockA(Some(Point::Leaf));

                        Transition(Target::submachine(entry).with("via_a"))
                    }
                    _ => Unhandled,
                }
            }
            State::DockA => {
                context.push("a.event");

                match event {
                    Event::Ping => Handled,
                    _ => Unhandled,
                }
            }
            State::DockB => match event {
                Event::Ping => {
                    context.push("b.ping");

                    Handled
                }
                Event::Poke => {
                    context.push("b.poke");

                    Handled
                }
                _ => {
                    context.push("b.event");

                    Unhandled
                }
            },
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

    fn composite_exit(&mut self, _composite: Composite, context: &mut Trace) -> Result<(), Never> {
        context.push("frame.exit");

        Ok(())
    }

    fn state_completion(
        &mut self,
        state: &mut State,
        context: &mut Trace,
    ) -> Result<Outcome<Self>, Never> {
        Ok(match state {
            State::DockA => {
                context.push("a.completion");

                Transition(Target::state(State::Idle).with("a.completed"))
            }
            State::Idle | State::DockB => Unhandled,
        })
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
            State::DockB => blocking::dispatch::<DockB, _>(self, event, context),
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
            Entrance::Entry(Entry::DockA(entry_point)) => {
                blocking::enter::<DockA, _>(self, State::DockA, entry_point, context)
            }
            Entrance::State(State::DockB) => {
                blocking::enter::<DockB, _>(self, State::DockB, None, context)
            }
            Entrance::State(state @ State::Idle) => Ok(Entered::State(state)),
        }
    }

    fn submachine_exit(&mut self, state: &State, context: &mut Trace) -> Result<(), Never> {
        match state {
            State::DockA => blocking::exit::<DockA, _>(self, context),
            State::DockB => blocking::exit::<DockB, _>(self, context),
            State::Idle => Ok(()),
        }
    }

    fn submachine_completed(&self, state: &State) -> bool {
        match state {
            State::DockA => blocking::completed::<DockA, Self>(self),
            State::DockB => blocking::completed::<DockB, Self>(self),
            State::Idle => false,
        }
    }
}
