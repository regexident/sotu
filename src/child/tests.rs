use core::cell::RefCell;
use core::fmt;
use std::rc::Rc;
use std::vec;
use std::vec::Vec;

use crate::{
    CompositeNode, HistoryKind, HistoryStore, Machine, Never, StateKind, StateNode, Submachine,
    Target,
};

// MARK: Machine

/// The names of the probes in the order in which they dropped.
type Log = Rc<RefCell<Vec<&'static str>>>;

/// A value that records its name in a log when it drops.
struct Probe {
    name: &'static str,
    log: Log,
}

impl Probe {
    fn new(name: &'static str, log: &Log) -> Self {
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

impl PartialEq for Probe {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}

impl fmt::Debug for Probe {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_tuple("Probe").field(&self.name).finish()
    }
}

#[derive(PartialEq, Debug)]
enum Leaf {
    Idle,
    Busy(Probe),
}

#[derive(Copy, Clone, PartialEq, Debug)]
enum Group {
    Region,
}

/// A history store that remembers only whether it holds a record.
#[derive(Default)]
struct Slot {
    recorded: bool,
}

impl StateNode<Bottom> for Leaf {
    fn parent(&self) -> Option<Group> {
        None
    }

    fn kind(&self) -> StateKind {
        StateKind::Simple
    }
}

impl CompositeNode<Bottom> for Group {
    fn parent(self) -> Option<Self> {
        None
    }

    fn initial(self) -> Target<Bottom> {
        Target::state(Leaf::Idle)
    }

    fn history(self) -> Option<HistoryKind> {
        Some(HistoryKind::Shallow)
    }

    fn history_default(self) -> Option<Target<Bottom>> {
        None
    }
}

impl HistoryStore<Bottom> for Slot {
    fn record(&mut self, _composite: Group, _state: &Leaf) {
        self.recorded = true;
    }

    fn take(&mut self, _composite: Group) -> Option<Leaf> {
        let recorded = core::mem::take(&mut self.recorded);

        recorded.then_some(Leaf::Idle)
    }
}

/// A machine without submachine states and with data that is not the default
/// of its type.
struct Bottom {
    marker: u8,
}

impl Default for Bottom {
    fn default() -> Self {
        Self { marker: 7 }
    }
}

impl Machine for Bottom {
    type State = Leaf;
    type CompositeState = Group;
    type Choice = Never;
    type SubmachineEntry = Never;
    type History = Slot;
    type Event = ();
    type Context<'ctx, 'data: 'ctx> = ();
    type Effect = Never;
    type Error = Never;
    type EntryPoint = Never;
    type ExitPoint = Never;

    fn initial() -> Target<Self> {
        Target::state(Leaf::Idle)
    }

    fn entry_point(entry_point: Never) -> Target<Self> {
        match entry_point {}
    }

    fn choice_parent(choice: &Never) -> Option<Group> {
        match *choice {}
    }
}

/// Records a history entry in `child`.
fn record(child: &mut Submachine<Bottom>) {
    child.history.record(Group::Region, &Leaf::Idle);
}

/// Takes the history entry out of `child`, and says whether there was one.
fn recorded(child: &mut Submachine<Bottom>) -> bool {
    child.history.take(Group::Region).is_some()
}

// MARK: Construction and access

#[test]
fn a_new_child_has_no_leaf_and_a_resumed_child_has_the_given_leaf() {
    let log = Log::default();
    let mut new = Submachine::new(Bottom::default());
    let mut resumed = Submachine::resume(Bottom::default(), Leaf::Busy(Probe::new("busy", &log)));

    assert_eq!(new.state(), None);
    assert_eq!(resumed.state(), Some(&Leaf::Busy(Probe::new("busy", &log))));
    assert!(!recorded(&mut new));
    assert!(!recorded(&mut resumed));
}

#[test]
fn default_child_wraps_default_data_and_gives_it_back_after_a_change() {
    let mut child = Submachine::<Bottom>::default();

    assert_eq!(child.state(), None);
    assert_eq!(child.marker, 7);

    child.marker = 9;

    assert_eq!(child.into_inner().marker, 9);
}

// MARK: Discard

#[test]
fn discard_drops_the_leaf_and_keeps_the_recorded_history() {
    let log = Log::default();
    let mut child = Submachine::resume(Bottom::default(), Leaf::Busy(Probe::new("busy", &log)));

    record(&mut child);
    child.discard();

    assert_eq!(*log.borrow(), vec!["busy"]);
    assert_eq!(child.state(), None);
    assert!(recorded(&mut child));
}

#[test]
fn discard_without_a_leaf_changes_nothing() {
    let mut child = Submachine::new(Bottom::default());

    record(&mut child);
    child.discard();

    assert_eq!(child.state(), None);
    assert!(recorded(&mut child));
}

// MARK: Reset

#[test]
fn reset_drops_the_leaf_and_empties_the_history() {
    let log = Log::default();
    let mut child = Submachine::resume(Bottom::default(), Leaf::Busy(Probe::new("busy", &log)));

    record(&mut child);
    child.reset();

    assert_eq!(*log.borrow(), vec!["busy"]);
    assert_eq!(child.state(), None);
    assert!(!recorded(&mut child));
}
