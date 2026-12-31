use core::cell::RefCell;
use core::fmt;
use std::format;
use std::rc::Rc;
use std::vec;
use std::vec::Vec;

use crate::{
    CompositeNode, HistoryKind, HistoryStore, Machine, Never, StateKind, StateNode, Submachine,
    Target,
};

// MARK: Machines with state-local drop probes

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

/// The leaves that every machine of this file shares.
#[derive(PartialEq, Debug)]
enum Leaf {
    Idle,
    Busy(Probe),
    Nested(Probe),
}

#[derive(Copy, Clone, PartialEq, Debug)]
enum Group {
    Region,
}

/// A history store that remembers only whether it holds a record.
#[derive(Default, Debug)]
struct Slot {
    recorded: bool,
}

impl<M: Machine<CompositeState = Group>> StateNode<M> for Leaf {
    fn parent(&self) -> Option<Group> {
        None
    }

    fn kind(&self) -> StateKind {
        match self {
            Self::Idle | Self::Busy(_) => StateKind::Simple,
            Self::Nested(_) => StateKind::Submachine,
        }
    }
}

impl<M: Machine<State = Leaf, CompositeState = Group>> CompositeNode<M> for Group {
    fn parent(self) -> Option<Self> {
        None
    }

    fn initial(self) -> Target<M> {
        Target::state(Leaf::Idle)
    }

    fn history(self) -> Option<HistoryKind> {
        Some(HistoryKind::Shallow)
    }

    fn history_default(self) -> Option<Target<M>> {
        None
    }
}

impl<M: Machine<State = Leaf, CompositeState = Group>> HistoryStore<M> for Slot {
    fn record(&mut self, _composite: Group, _state: &Leaf) {
        self.recorded = true;
    }

    fn get(&self, _composite: Group) -> Option<&Leaf> {
        self.recorded.then_some(&Leaf::Idle)
    }

    fn copy(&self, _composite: Group) -> Option<Leaf> {
        self.recorded.then_some(Leaf::Idle)
    }

    fn take(&mut self, _composite: Group) -> Option<Leaf> {
        let recorded = core::mem::take(&mut self.recorded);

        recorded.then_some(Leaf::Idle)
    }
}

/// Implements `Machine` for a type with the shared leaves, so that each level
/// of a nesting is a machine of its own type. The items are the functions that
/// differ between the levels.
macro_rules! level {
    ($machine:ident { $($item:item)* }) => {
        impl Machine for $machine {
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

            $($item)*
        }
    };
}

/// A machine without submachine states.
#[derive(Debug)]
struct Bottom {
    marker: u8,
}

impl Default for Bottom {
    fn default() -> Self {
        Self { marker: 7 }
    }
}

level!(Bottom {});

/// A machine with one submachine field.
#[derive(Default, Debug)]
struct Middle {
    bottom: Submachine<Bottom>,
}

level!(Middle {
    fn discard_submachine(&mut self, state: &Leaf) {
        assert!(matches!(state, Leaf::Nested(_)));

        self.bottom.discard();
    }

    fn reset_submachines(&mut self) {
        self.bottom.reset();
    }
});

/// A machine whose child has a submachine field in turn.
#[derive(Default)]
struct Top {
    middle: Submachine<Middle>,
}

level!(Top {
    fn discard_submachine(&mut self, state: &Leaf) {
        assert!(matches!(state, Leaf::Nested(_)));

        self.middle.discard();
    }

    fn reset_submachines(&mut self) {
        self.middle.reset();
    }
});

/// Records a history entry in `history`.
fn record<M: Machine<State = Leaf, CompositeState = Group>>(history: &mut M::History) {
    history.record(Group::Region, &Leaf::Idle);
}

/// Takes the history entry out of `history`, and says whether there was one.
fn recorded<M: Machine<State = Leaf, CompositeState = Group>>(history: &mut M::History) -> bool {
    history.take(Group::Region).is_some()
}

/// Returns three nested children that all have an active leaf, and the log of
/// their probes. The leaf of each level is a submachine state, except the
/// innermost one.
fn active_nesting() -> (Submachine<Top>, Log) {
    let log = Log::default();
    let bottom = Submachine::resume(Bottom::default(), Leaf::Busy(Probe::new("bottom", &log)));
    let middle = Submachine::resume(Middle { bottom }, Leaf::Nested(Probe::new("middle", &log)));
    let top = Submachine::resume(Top { middle }, Leaf::Nested(Probe::new("top", &log)));

    (top, log)
}

// MARK: Construction and access

#[test]
fn a_new_child_has_no_leaf_and_a_resumed_child_has_the_given_leaf() {
    let mut new = Submachine::new(Bottom::default());
    let mut resumed = Submachine::resume(Bottom::default(), Leaf::Idle);

    assert_eq!(new.state(), None);
    assert_eq!(resumed.state(), Some(&Leaf::Idle));
    assert!(!recorded::<Bottom>(&mut new.history));
    assert!(!recorded::<Bottom>(&mut resumed.history));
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
fn discard_drops_nested_leaves_innermost_first_and_leaves_no_state() {
    let (mut top, log) = active_nesting();

    top.discard();

    assert_eq!(*log.borrow(), vec!["bottom", "middle", "top"]);
    assert_eq!(top.state(), None);
    assert_eq!(top.middle.state(), None);
    assert_eq!(top.middle.bottom.state(), None);
}

#[test]
fn discard_keeps_the_recorded_history() {
    let log = Log::default();
    let mut child = Submachine::resume(Bottom::default(), Leaf::Busy(Probe::new("busy", &log)));

    record::<Bottom>(&mut child.history);
    child.discard();

    assert_eq!(*log.borrow(), vec!["busy"]);
    assert_eq!(child.state(), None);
    assert!(recorded::<Bottom>(&mut child.history));
}

#[test]
fn discard_of_a_simple_leaf_does_not_call_the_hook_for_submachine_states() {
    // `Bottom` has no submachine states, so its hook asserts in a debug build.
    let log = Log::default();
    let mut child = Submachine::resume(Bottom::default(), Leaf::Busy(Probe::new("busy", &log)));

    child.discard();

    assert_eq!(*log.borrow(), vec!["busy"]);
    assert_eq!(child.state(), None);
}

#[test]
fn discard_without_a_leaf_changes_nothing() {
    let mut child = Submachine::<Top>::default();

    record::<Top>(&mut child.history);
    child.discard();

    assert_eq!(child.state(), None);
    assert!(recorded::<Top>(&mut child.history));
}

#[test]
fn discard_of_a_record_drops_that_record_alone() {
    let (mut top, log) = active_nesting();

    top.middle.keep_as_record();
    top.keep_as_record();
    top.discard();

    assert_eq!(*log.borrow(), vec!["top"]);
    assert!(!top.is_recorded());
    assert!(top.middle.is_recorded());
}

// MARK: Reset

#[test]
fn reset_empties_the_history_and_resets_children_that_are_not_active() {
    let log = Log::default();
    let bottom = Submachine::resume(Bottom::default(), Leaf::Busy(Probe::new("bottom", &log)));
    let middle = Submachine::resume(Middle { bottom }, Leaf::Idle);
    let mut top = Submachine::resume(Top { middle }, Leaf::Idle);

    record::<Top>(&mut top.history);
    record::<Middle>(&mut top.middle.history);
    record::<Bottom>(&mut top.middle.bottom.history);

    top.reset();

    assert_eq!(top.state(), None);
    assert_eq!(top.middle.state(), None);
    assert_eq!(top.middle.bottom.state(), None);
    assert!(!recorded::<Top>(&mut top.history));
    assert!(!recorded::<Middle>(&mut top.middle.history));
    assert!(!recorded::<Bottom>(&mut top.middle.bottom.history));
    assert_eq!(*log.borrow(), vec!["bottom"]);
}

#[test]
fn reset_drops_nested_leaves_innermost_first_and_leaves_no_state() {
    let (mut top, log) = active_nesting();

    top.reset();

    assert_eq!(*log.borrow(), vec!["bottom", "middle", "top"]);
    assert_eq!(top.state(), None);
    assert_eq!(top.middle.state(), None);
    assert_eq!(top.middle.bottom.state(), None);
}

// MARK: Debug output

#[test]
fn debug_output_shows_the_data_the_leaf_and_the_history_of_a_child() {
    let mut child = Submachine::resume(Bottom::default(), Leaf::Idle);

    record::<Bottom>(&mut child.history);

    assert_eq!(
        format!("{child:?}"),
        "Submachine { machine: Bottom { marker: 7 }, leaf: Some(Idle), history: Slot { recorded: true } }"
    );
}

#[test]
fn debug_output_of_a_child_without_a_leaf_shows_no_leaf_and_an_empty_history() {
    let new = Submachine::new(Bottom::default());
    let mut with_record = Submachine::resume(Bottom::default(), Leaf::Idle);

    with_record.keep_as_record();

    for child in [new, with_record] {
        assert_eq!(
            format!("{child:?}"),
            "Submachine { machine: Bottom { marker: 7 }, leaf: None, history: Slot { recorded: false } }"
        );
    }
}

#[test]
fn debug_output_of_a_nested_child_shows_the_child_of_the_child_in_its_data() {
    let middle = Submachine::resume(Middle::default(), Leaf::Idle);

    assert_eq!(
        format!("{middle:?}"),
        "Submachine { machine: Middle { bottom: Submachine { machine: Bottom { marker: 7 }, leaf: None, history: Slot { recorded: false } } }, leaf: Some(Idle), history: Slot { recorded: false } }"
    );
}
