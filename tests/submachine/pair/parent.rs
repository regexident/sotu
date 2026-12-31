//! The parent of the pair.
//!
//! ```plain
//! initial: Idle
//!
//! Frame
//!   DockA (submachine state of Child, completes into Idle)
//!     Quit: terminate, in a root parent
//! Idle
//! DockB (submachine state of Child)
//! ```
//!
//! `DockA` uses the event map `Probe`, and `DockB` uses the event map `MapB`
//! of the fixture. The continuation of `DockA` maps the exit point of the child
//! to `Idle`, and the one of `DockB` to the choice `Out`, which goes to `Idle`
//! with the effect "b.out".
//!
//! The parent is generic over its child, and it can be the child itself. The
//! type `Parent<Parent<Child>>` has a submachine state inside a submachine
//! state without a third machine. The entry point `Point::Leaf` of the parent
//! goes to `DockA` through the same entry point of its child.
//!
//! The completion transition of a parent that halts goes to the terminate
//! pseudostate with the effect "a.halt". The choice `Out` of such a parent goes
//! there with the effect "b.out".
//!
//! A root parent recovers from a failure into `Idle`. A parent below the root
//! that gives up recovers into `DockA` through `Point::Filed` of its child. The
//! child is then in a final state, and the completion transition of `DockA`
//! goes to the exit point `Out`.

use sotu::blocking::Behavior;
use sotu::prelude::*;
use sotu::submachine::blocking::{self, Binding};
use sotu::submachine::{DispatchFailure, Dispatched, EnterFailure, Entered, Entrance};
use sotu::{CompositeNode, EventMap, HistoryKind, Probe, StateKind, StateNode, Submachine};

use super::child::{Child, Event, Exit, Fault, Marker, Point, record};
use crate::Trace;

#[derive(Eq, PartialEq, Debug)]
pub enum State {
    Idle,
    DockA(Option<Marker>),
    DockB,
}

/// What a parent needs of the child of its submachine states. `Child` and
/// `Parent` implement it.
pub trait Docked:
    Behavior<Event = Event, Error = Fault, EntryPoint = Point, ExitPoint = Exit>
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

/// The choice that continues after the child of `DockB` left.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Choice {
    Out,
}

/// The data of the parent. It owns one child for each submachine state.
#[derive(Default)]
pub struct Parent<C: Docked> {
    pub dock_a: Submachine<C>,
    pub dock_b: Submachine<C>,
    /// The parent is the root: it handles `Quit` and recovers from a failure,
    /// which a parent below the root leaves to it.
    pub root: bool,
    /// The parent is below the root, and it recovers from a failure into its
    /// exit point.
    pub gives_up: bool,
    /// The completion transition of `DockA` and the choice `Out` go to the
    /// terminate pseudostate.
    pub halts: bool,
    /// The effect with this name fails.
    pub failing_effect: Option<&'static str>,
}

impl<C: Docked> Machine for Parent<C> {
    type State = State;
    type CompositeState = Composite;
    type Choice = Choice;
    type SubmachineEntry = Entry;
    type History = ();
    type Event = Event;
    type Context<'ctx, 'data: 'ctx> = Trace;
    type Effect = &'static str;
    type Error = Fault;
    type EntryPoint = Point;
    type ExitPoint = Exit;

    fn initial() -> Target<Self> {
        Target::state(State::Idle)
    }

    fn entry_point(entry_point: Point) -> Target<Self> {
        match entry_point {
            Point::Leaf => Target::submachine(Entry::DockA(Some(Point::Leaf))).with("parent.point"),
            Point::Filed => {
                Target::submachine(Entry::DockA(Some(Point::Filed))).with("parent.filed")
            }
        }
    }

    fn choice_parent(choice: &Choice) -> Option<Composite> {
        match choice {
            Choice::Out => None,
        }
    }

    fn submachine_parent(entry: &Entry) -> Option<Composite> {
        match entry {
            Entry::DockA(_) => Some(Composite::Frame),
        }
    }

    fn discard_submachine(&mut self, state: &State) {
        match state {
            State::DockA(_) => self.dock_a.discard(),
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
            Self::DockA(_) => Some(Composite::Frame),
        }
    }

    fn kind(&self) -> StateKind {
        match self {
            Self::Idle => StateKind::Simple,
            Self::DockA(_) | Self::DockB => StateKind::Submachine,
        }
    }
}

impl<C: Docked> CompositeNode<Parent<C>> for Composite {
    fn parent(self) -> Option<Self> {
        None
    }

    fn initial(self) -> Target<Parent<C>> {
        Target::state(State::DockA(None))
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
/// child receives `Ping` for `Poke`, `Leave` as it is, and no other event.
struct MapB;

impl EventMap<Event, Event> for MapB {
    fn project(event: Event) -> Result<Event, Event> {
        match event {
            Event::Poke => Ok(Event::Ping),
            Event::Leave => Ok(Event::Leave),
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

    fn entry(_parent: &mut Parent<C>, context: &mut Trace) -> Result<(), Fault> {
        record(context, "a.entry");

        Ok(())
    }

    fn exit(_parent: &mut Parent<C>, context: &mut Trace) -> Result<(), Fault> {
        record(context, "a.exit");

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
            Exit::Out => Target::choice(Choice::Out),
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
    ) -> Result<Outcome<Self>, Fault> {
        Ok(match state {
            State::Idle => {
                record(context, "idle.event");

                match event {
                    Event::ToA => Transition(Target::state(State::DockA(None)).with("to_a")),
                    Event::ToB => Transition(Target::state(State::DockB).with("to_b")),
                    Event::ViaA => {
                        let entry = Entry::DockA(Some(Point::Leaf));

                        Transition(Target::submachine(entry).with("via_a"))
                    }
                    _ => Unhandled,
                }
            }
            State::DockA(_) => {
                record(context, "a.event");

                match event {
                    Event::Ping => Handled,
                    Event::Quit if self.root => Transition(Target::terminate()),
                    _ => Unhandled,
                }
            }
            State::DockB => match event {
                Event::Ping => {
                    record(context, "b.ping");

                    Handled
                }
                Event::Poke => {
                    record(context, "b.poke");

                    Handled
                }
                _ => {
                    record(context, "b.event");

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
    ) -> Result<Outcome<Self>, Fault> {
        record(context, "frame.event");

        Ok(Unhandled)
    }

    fn state_entry(&mut self, state: &mut State, context: &mut Trace) -> Result<(), Fault> {
        if *state == State::Idle {
            record(context, "idle.entry");
        }

        Ok(())
    }

    fn composite_entry(&mut self, _composite: Composite, context: &mut Trace) -> Result<(), Fault> {
        record(context, "frame.entry");

        Ok(())
    }

    fn state_exit(&mut self, state: &mut State, context: &mut Trace) -> Result<(), Fault> {
        if *state == State::Idle {
            record(context, "idle.exit");
        }

        Ok(())
    }

    fn composite_exit(&mut self, _composite: Composite, context: &mut Trace) -> Result<(), Fault> {
        record(context, "frame.exit");

        Ok(())
    }

    fn state_completion(
        &mut self,
        state: &mut State,
        context: &mut Trace,
    ) -> Result<Outcome<Self>, Fault> {
        Ok(match state {
            State::DockA(_) => {
                record(context, "a.completion");

                match (self.halts, self.gives_up) {
                    (true, _) => Transition(Target::terminate().with("a.halt")),
                    (false, true) => Transition(Target::exit(Exit::Out).with("parent.give_up")),
                    (false, false) => Transition(Target::state(State::Idle).with("a.completed")),
                }
            }
            State::Idle | State::DockB => Unhandled,
        })
    }

    fn effect(&mut self, effect: &'static str, context: &mut Trace) -> Result<(), Fault> {
        record(context, effect);

        if self.failing_effect == Some(effect) {
            return Err(Fault);
        }

        Ok(())
    }

    fn choice(&mut self, choice: Choice, _context: &mut Trace) -> Result<Target<Self>, Fault> {
        let target = match (choice, self.halts) {
            (Choice::Out, true) => Target::terminate(),
            (Choice::Out, false) => Target::state(State::Idle),
        };

        Ok(target.with("b.out"))
    }

    fn recovery(&mut self, _error: &Fault, context: &mut Trace) -> Option<Target<Self>> {
        if self.gives_up {
            record(context, "parent.give_up_recovery");

            let entry = Entry::DockA(Some(Point::Filed));

            return Some(Target::submachine(entry).with("parent.recall"));
        }

        if !self.root {
            return None;
        }

        record(context, "parent.recovery");

        Some(Target::state(State::Idle))
    }

    fn submachine_dispatch(
        &mut self,
        state: &State,
        event: Event,
        context: &mut Trace,
    ) -> Result<Dispatched<Self>, DispatchFailure<Self>> {
        match state {
            State::DockA(_) => blocking::dispatch::<DockA, _>(self, event, context),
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
            Entrance::State(state @ State::DockA(_)) => {
                blocking::enter::<DockA, _>(self, state, None, context)
            }
            Entrance::Entry(Entry::DockA(entry_point)) => {
                blocking::enter::<DockA, _>(self, State::DockA(None), entry_point, context)
            }
            Entrance::State(State::DockB) => {
                blocking::enter::<DockB, _>(self, State::DockB, None, context)
            }
            Entrance::Restored(state @ State::DockA(_)) => {
                blocking::restore::<DockA, _>(self, state, context)
            }
            Entrance::Restored(State::DockB) => {
                blocking::restore::<DockB, _>(self, State::DockB, context)
            }
            Entrance::State(state @ State::Idle) | Entrance::Restored(state @ State::Idle) => {
                Ok(Entered::State(state))
            }
        }
    }

    fn submachine_exit(&mut self, state: &State, context: &mut Trace) -> Result<(), Fault> {
        match state {
            State::DockA(_) => blocking::exit::<DockA, _>(self, context),
            State::DockB => blocking::exit::<DockB, _>(self, context),
            State::Idle => Ok(()),
        }
    }

    fn submachine_completed(&self, state: &State) -> bool {
        match state {
            State::DockA(_) => blocking::completed::<DockA, Self>(self),
            State::DockB => blocking::completed::<DockB, Self>(self),
            State::Idle => false,
        }
    }
}
