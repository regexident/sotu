//! A machine that nests in itself, to test the order in which a wrapper drops a
//! chain of active submachines.
//!
//! Each level has the leaves `Idle`, `Busy` and `Nested`. The leaves `Busy` and
//! `Nested` hold a probe that writes its name to a log when it drops, so the log
//! shows the order of the drops. A level has at most one submachine field, and
//! the field holds a level of the same type. The leaf `Nested` is the
//! submachine state of the field.

use core::cell::RefCell;
use std::boxed::Box;
use std::rc::Rc;
use std::vec::Vec;

use sotu::{EventMap, Machine, Never, StateKind, StateNode, Submachine, Target};

/// The names of the probes in the order in which they dropped.
pub(crate) type Log = Rc<RefCell<Vec<&'static str>>>;

/// A value that records its name in a log when it drops.
#[derive(PartialEq, Debug)]
pub(crate) struct Probe {
    name: &'static str,
    log: Log,
}

impl Probe {
    pub(crate) fn new(name: &'static str, log: &Log) -> Self {
        Self {
            name,
            log: Rc::clone(log),
        }
    }
}

impl Drop for Probe {
    fn drop(&mut self) {
        self.log.borrow_mut().push(self.name);
    }
}

/// The leaves of a level.
#[derive(PartialEq, Debug)]
pub(crate) enum Leaf {
    Idle,
    Busy(Probe),
    Nested(Probe),
}

impl StateNode<Level> for Leaf {
    fn parent(&self) -> Option<Never> {
        None
    }

    fn kind(&self) -> StateKind {
        match self {
            Self::Idle | Self::Busy(_) => StateKind::Simple,
            Self::Nested(_) => StateKind::Submachine,
        }
    }
}

/// The event map of a level, which gives each event to the child.
pub(crate) struct Same;

impl EventMap<(), ()> for Same {
    fn project(event: ()) -> Result<(), ()> {
        Ok(event)
    }

    fn embed(event: ()) {
        event
    }
}

/// A machine with one submachine field, whose child is a machine of the same
/// type.
#[derive(Default, Debug)]
pub(crate) struct Level {
    /// The child of the leaf `Leaf::Nested`, if the level has one. The box
    /// gives the recursive type a size.
    pub(crate) next: Option<Box<Submachine<Level>>>,

    /// The leaf `Leaf::Nested` of the level goes to the exit point on an
    /// event.
    pub(crate) leaves: bool,
}

/// The exit points of a level.
#[derive(Copy, Clone, PartialEq, Debug)]
pub(crate) enum ChainExit {
    Out,
}

impl Level {
    /// Returns the number of submachines below this level that have a leaf.
    pub(crate) fn active_below(&self) -> usize {
        match &self.next {
            Some(next) => usize::from(next.state().is_some()) + next.active_below(),
            None => 0,
        }
    }
}

impl Machine for Level {
    type State = Leaf;
    type CompositeState = Never;
    type Choice = Never;
    type SubmachineEntry = Never;
    type History = ();
    type Event = ();
    type Context<'ctx, 'data: 'ctx> = ();
    type Effect = Never;
    type Error = Never;
    type EntryPoint = Never;
    type ExitPoint = ChainExit;

    fn initial() -> Target<Self> {
        Target::state(Leaf::Idle)
    }

    fn entry_point(entry_point: Never) -> Target<Self> {
        match entry_point {}
    }

    fn choice_parent(choice: &Never) -> Option<Never> {
        match *choice {}
    }

    fn discard_submachine(&mut self, state: &Leaf) {
        debug_assert!(matches!(state, Leaf::Nested(_)));

        if let Some(next) = &mut self.next {
            next.discard();
        }
    }

    fn reset_submachines(&mut self) {
        if let Some(next) = &mut self.next {
            next.reset();
        }
    }
}

/// Returns a level whose field holds a chain of active submachines.
///
/// The first name belongs to the probe in the leaf of the child of the level,
/// the second to the probe in the leaf of the child of that child, and so on.
/// Each leaf is `Leaf::Nested`, except the last one, which is `Leaf::Busy`.
pub(crate) fn nested(log: &Log, names: &[&'static str]) -> Level {
    let Some((name, rest)) = names.split_first() else {
        return Level::default();
    };

    let probe = Probe::new(name, log);
    let leaf = if rest.is_empty() {
        Leaf::Busy(probe)
    } else {
        Leaf::Nested(probe)
    };

    Level {
        next: Some(Box::new(Submachine::resume(nested(log, rest), leaf))),
        leaves: false,
    }
}
