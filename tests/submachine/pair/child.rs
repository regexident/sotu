//! The child of the submachine states of the pair.
//!
//! ```plain
//! initial: Region, effect "child.initial"
//!
//! Region (initial: Leaf, effect "region.initial")
//!   Leaf: terminate on `Halt`, new `Leaf` on `Renew`, choice `Again` on
//!     `Pick`, exit behavior that can fail
//!   choice Again: new `Leaf`, effect "child.again" that can fail
//! Done (final)
//!
//! entry point `Point::Leaf`: Leaf, effect "child.point"
//! entry point `Point::Filed`: Filed (final), effect "child.filed"
//! exit point `Exit::Out`
//! ```
//!
//! A child that recovers goes to `Done`.
//!
//! Every behavior writes its name to the context, so a test reads the whole
//! trace of a step. A test can give a state a marker, which writes its name
//! when the state drops.

use core::cell::RefCell;

use sotu::blocking::Behavior;
use sotu::prelude::*;
use sotu::{CompositeNode, HistoryKind, StateKind, StateNode, SubEvent};

use crate::Trace;

thread_local! {
    /// The names of the markers that dropped since the last record.
    static DROPS: RefCell<Trace> = const { RefCell::new(Trace::new()) };
}

/// Writes its name to the trace when it drops.
#[derive(Eq, PartialEq, Debug)]
pub struct Marker(pub &'static str);

impl Drop for Marker {
    fn drop(&mut self) {
        DROPS.with_borrow_mut(|drops| drops.push(self.0));
    }
}

/// Returns the names of the markers that dropped since the last record.
pub fn take_drops() -> Trace {
    DROPS.take()
}

/// Writes `name` to the trace, after the markers that dropped since the last
/// record. The trace therefore shows where each drop is between the behaviors.
pub fn record(trace: &mut Trace, name: &'static str) {
    trace.append(&mut take_drops());
    trace.push(name);
}

/// The error of the two machines of the pair.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct Fault;

/// The event type of the two machines of the pair.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Event {
    /// No state of the child handles it.
    Ping,
    /// The event map of `DockB` turns it into `Ping` for the child.
    Poke,
    /// `Leaf` goes to `Done`.
    Finish,
    /// `Leaf` goes to a new `Leaf`, whose marker writes `drop.next`.
    Renew,
    /// `Leaf` goes to the exit point `Out`.
    Leave,
    /// `Leaf` goes to the terminate pseudostate.
    Halt,
    /// `Leaf` goes through the choice `Again` to a new `Leaf`, whose marker
    /// writes `drop.next`.
    Pick,
    /// `DockA` of a root parent goes to the terminate pseudostate.
    Quit,
    /// `Idle` of the parent goes to `DockA`.
    ToA,
    /// `Idle` of the parent goes to `DockA` through an entry point of the
    /// child.
    ViaA,
    /// `Idle` of the parent goes to `DockB`.
    ToB,
}

/// The map `Probe` gives each event to the child without a change.
impl SubEvent<Event> for Event {
    fn project(event: Event) -> Result<Self, Event> {
        Ok(event)
    }

    fn embed(self) -> Event {
        self
    }
}

/// The choice of the child.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct Again;

/// The entry points of the child.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Point {
    /// Goes to `Leaf` in `Region`.
    Leaf,
    /// Goes to the final state `Filed`, whose marker writes `drop.record`.
    Filed,
}

/// The exit points of the child.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Exit {
    Out,
}

#[derive(Eq, PartialEq, Debug)]
pub enum State {
    Leaf(Option<Marker>),
    Done,
    /// A final state with data, so that a test can see when a record of it
    /// drops.
    Filed(Marker),
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Composite {
    Region,
}

#[derive(Default, Debug)]
pub struct Child {
    /// The exit behavior of `Leaf` fails.
    pub fail_exit: bool,
    /// The child recovers from a failure into the final state `Done`.
    pub recovers: bool,
    /// The effect of the target of the choice `Again` fails.
    pub fail_again: bool,
}

impl Machine for Child {
    type State = State;
    type CompositeState = Composite;
    type Choice = Again;
    type SubmachineEntry = Never;
    type History = ();
    type Event = Event;
    type Context<'ctx, 'data: 'ctx> = Trace;
    type Effect = &'static str;
    type Error = Fault;
    type EntryPoint = Point;
    type ExitPoint = Exit;

    fn initial() -> Target<Self> {
        Target::composite(Composite::Region).with("child.initial")
    }

    fn entry_point(entry_point: Point) -> Target<Self> {
        match entry_point {
            Point::Leaf => Target::state(State::Leaf(None)).with("child.point"),
            Point::Filed => Target::state(State::Filed(Marker("drop.record"))).with("child.filed"),
        }
    }

    fn choice_parent(_choice: &Again) -> Option<Composite> {
        Some(Composite::Region)
    }
}

impl StateNode<Child> for State {
    fn parent(&self) -> Option<Composite> {
        match self {
            Self::Leaf(_) => Some(Composite::Region),
            Self::Done | Self::Filed(_) => None,
        }
    }

    fn kind(&self) -> StateKind {
        match self {
            Self::Leaf(_) => StateKind::Simple,
            Self::Done | Self::Filed(_) => StateKind::Final,
        }
    }
}

impl CompositeNode<Child> for Composite {
    fn parent(self) -> Option<Self> {
        None
    }

    fn initial(self) -> Target<Child> {
        Target::state(State::Leaf(None)).with("region.initial")
    }

    fn history(self) -> Option<HistoryKind> {
        None
    }

    fn history_default(self) -> Option<Target<Child>> {
        None
    }
}

impl Behavior for Child {
    fn state_event(
        &mut self,
        state: &mut State,
        event: &Event,
        context: &mut Trace,
    ) -> Result<Outcome<Self>, Fault> {
        // The engine selects no transition from a final state.
        if matches!(state, State::Done | State::Filed(_)) {
            return Ok(Unhandled);
        }

        record(context, "leaf.event");

        Ok(match event {
            Event::Finish => Transition(Target::state(State::Done).with("child.finish")),
            Event::Leave => Transition(Target::exit(Exit::Out).with("child.out")),
            Event::Halt => Transition(Target::terminate()),
            Event::Renew => Transition(Target::state(State::Leaf(Some(Marker("drop.next"))))),
            Event::Pick => Transition(Target::choice(Again)),
            _ => Unhandled,
        })
    }

    fn composite_event(
        &mut self,
        _composite: Composite,
        _event: &Event,
        context: &mut Trace,
    ) -> Result<Outcome<Self>, Fault> {
        record(context, "region.event");

        Ok(Unhandled)
    }

    fn state_entry(&mut self, state: &mut State, context: &mut Trace) -> Result<(), Fault> {
        if matches!(state, State::Leaf(_)) {
            record(context, "leaf.entry");
        }

        Ok(())
    }

    fn composite_entry(&mut self, _composite: Composite, context: &mut Trace) -> Result<(), Fault> {
        record(context, "region.entry");

        Ok(())
    }

    fn state_exit(&mut self, state: &mut State, context: &mut Trace) -> Result<(), Fault> {
        if matches!(state, State::Leaf(_)) {
            record(context, "leaf.exit");

            if self.fail_exit {
                return Err(Fault);
            }
        }

        Ok(())
    }

    fn composite_exit(&mut self, _composite: Composite, context: &mut Trace) -> Result<(), Fault> {
        record(context, "region.exit");

        Ok(())
    }

    fn effect(&mut self, effect: &'static str, context: &mut Trace) -> Result<(), Fault> {
        record(context, effect);

        if self.fail_again && effect == "child.again" {
            return Err(Fault);
        }

        Ok(())
    }

    fn choice(&mut self, _choice: Again, context: &mut Trace) -> Result<Target<Self>, Fault> {
        record(context, "child.choice");

        let next = State::Leaf(Some(Marker("drop.next")));

        Ok(Target::state(next).with("child.again"))
    }

    fn recovery(&mut self, _error: &Fault, context: &mut Trace) -> Option<Target<Self>> {
        if !self.recovers {
            return None;
        }

        record(context, "child.recovery");

        Some(Target::state(State::Done))
    }
}
