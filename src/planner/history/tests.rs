//! Tests of the history functions of the planner on a hand-written hierarchy.
//!
//! ```plain
//! top region
//!   Idle
//!   Closed (final)
//!   Outer (composite, shallow history)
//!     Near
//!     Stop (final)
//!     Inner (composite, deep history)
//!       Deep
//!       Spare
//!       Done (final)
//!   Dock (composite, shallow history, default history target Dockside)
//!     Dockside
//!     Berth
//!   Vault (composite, deep history, default history target Latch)
//!     Cell
//!     Gate (composite)
//!       Latch
//!   Plain (composite)
//!     Only
//! ```
//!
//! The store keeps the leaf of the last record for each composite state. It
//! accepts a record for each composite state, also for one without history, so
//! that a test sees which composite states the planner records for.

use std::vec;
use std::vec::Vec;

use crate::planner::{Region, record_departed, record_exit, retains_leaf};
use crate::target::Vertex;
use crate::{
    CompositeNode, HistoryKind, HistoryStore, Machine, Never, StateKind, StateNode, Target,
};

struct Tree;

#[derive(Clone, Eq, PartialEq, Debug)]
enum TreeState {
    Idle,
    Closed,
    Near,
    Stop,
    Deep,
    Spare,
    Done,
    Dockside,
    Berth,
    Cell,
    Latch,
    Only,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
enum TreeComposite {
    Outer,
    Inner,
    Dock,
    Vault,
    Gate,
    Plain,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
enum TreeChoice {
    Pick,
}

use TreeComposite::{Dock, Gate, Inner, Outer, Plain, Vault};
use TreeState::{Deep, Idle, Latch, Only};

#[derive(Default)]
struct Slots(Vec<(TreeComposite, TreeState)>);

impl HistoryStore<Tree> for Slots {
    fn record(&mut self, composite: TreeComposite, state: &TreeState) {
        self.0.retain(|(recorded, _)| *recorded != composite);
        self.0.push((composite, state.clone()));
    }

    fn take(&mut self, composite: TreeComposite) -> Option<TreeState> {
        let position = self
            .0
            .iter()
            .position(|(recorded, _)| *recorded == composite)?;

        Some(self.0.remove(position).1)
    }
}

impl Machine for Tree {
    type State = TreeState;
    type CompositeState = TreeComposite;
    type Choice = TreeChoice;
    type SubmachineEntry = Never;
    type History = Slots;
    type Event = ();
    type Context<'ctx, 'data: 'ctx> = ();
    type Effect = Never;
    type Error = Never;
    type EntryPoint = Never;
    type ExitPoint = Never;

    fn initial() -> Target<Self> {
        Target::state(Idle)
    }

    fn entry_point(entry_point: Never) -> Target<Self> {
        match entry_point {}
    }

    fn choice_parent(_choice: &TreeChoice) -> Option<TreeComposite> {
        None
    }
}

impl StateNode<Tree> for TreeState {
    fn parent(&self) -> Option<TreeComposite> {
        match self {
            Self::Idle | Self::Closed => None,
            Self::Near | Self::Stop => Some(Outer),
            Self::Deep | Self::Spare | Self::Done => Some(Inner),
            Self::Dockside | Self::Berth => Some(Dock),
            Self::Cell => Some(Vault),
            Self::Latch => Some(Gate),
            Self::Only => Some(Plain),
        }
    }

    fn kind(&self) -> StateKind {
        match self {
            Self::Closed | Self::Stop | Self::Done => StateKind::Final,
            _ => StateKind::Simple,
        }
    }
}

impl CompositeNode<Tree> for TreeComposite {
    fn parent(self) -> Option<Self> {
        match self {
            Outer | Dock | Vault | Plain => None,
            Inner => Some(Outer),
            Gate => Some(Vault),
        }
    }

    fn initial(self) -> Target<Tree> {
        match self {
            Outer => Target::state(TreeState::Near),
            Inner => Target::state(Deep),
            Dock => Target::state(TreeState::Berth),
            Vault => Target::state(TreeState::Cell),
            Gate => Target::state(Latch),
            Plain => Target::state(Only),
        }
    }

    fn history(self) -> Option<HistoryKind> {
        match self {
            Outer | Dock => Some(HistoryKind::Shallow),
            Inner | Vault => Some(HistoryKind::Deep),
            Gate | Plain => None,
        }
    }

    fn history_default(self) -> Option<Target<Tree>> {
        match self {
            Dock => Some(Target::state(TreeState::Dockside)),
            Vault => Some(Target::state(Latch)),
            _ => None,
        }
    }
}

/// Records `leaf` for a segment that exits up to `boundary` and returns the
/// slots of the store.
fn recorded(leaf: &TreeState, boundary: Region<Tree>) -> Vec<(TreeComposite, TreeState)> {
    let mut slots = Slots::default();

    record_exit::<Tree>(&mut slots, leaf, boundary);

    slots.0
}

// MARK: Record at exit

#[test]
fn exit_records_the_leaf_in_each_exited_composite_state_with_history() {
    let slots = recorded(&Deep, None);

    assert_eq!(slots, vec![(Inner, Deep), (Outer, Deep)]);
}

#[test]
fn exit_records_nothing_for_a_composite_state_that_the_boundary_keeps() {
    let slots = recorded(&Deep, Some(Outer));

    assert_eq!(slots, vec![(Inner, Deep)]);
}

#[test]
fn exit_records_nothing_for_a_composite_state_without_history() {
    // The store accepts a record for `Plain`, so only the planner can skip it.
    let slots = recorded(&Only, None);

    assert_eq!(slots, vec![]);
}

#[test]
fn exit_skips_a_composite_state_without_history_between_two_with_history() {
    let slots = recorded(&Latch, None);

    assert_eq!(slots, vec![(Vault, Latch)]);
}

#[test]
fn exit_records_the_leaf_that_exits_and_not_a_fixed_state() {
    let slots = recorded(&TreeState::Spare, Some(Outer));

    assert_eq!(slots, vec![(Inner, TreeState::Spare)]);
}

#[test]
fn exit_records_a_final_leaf_that_is_directly_in_the_composite_state() {
    let slots = recorded(&TreeState::Stop, None);

    assert_eq!(slots, vec![(Outer, TreeState::Stop)]);
}

#[test]
fn exit_of_a_leaf_in_the_top_region_records_nothing() {
    assert_eq!(recorded(&Idle, None), vec![]);
    assert_eq!(recorded(&TreeState::Closed, None), vec![]);
}

#[test]
fn exit_of_a_final_leaf_records_the_final_state() {
    let slots = recorded(&TreeState::Done, None);

    assert_eq!(
        slots,
        vec![(Inner, TreeState::Done), (Outer, TreeState::Done)]
    );
}

// MARK: Leaf kept for a choice

#[test]
fn a_choice_keeps_the_leaf_if_the_boundary_has_history() {
    let target = Vertex::<Tree>::Choice(TreeChoice::Pick);

    assert!(retains_leaf::<Tree>(Some(Inner), &target));
}

#[test]
fn a_choice_keeps_the_leaf_if_a_composite_state_above_the_boundary_has_history() {
    let target = Vertex::<Tree>::Choice(TreeChoice::Pick);

    assert!(retains_leaf::<Tree>(Some(Gate), &target));
}

#[test]
fn a_choice_drops_the_leaf_if_no_composite_state_above_the_boundary_has_history() {
    let target = Vertex::<Tree>::Choice(TreeChoice::Pick);

    assert!(!retains_leaf::<Tree>(Some(Plain), &target));
    assert!(!retains_leaf::<Tree>(None, &target));
}

#[test]
fn a_vertex_that_is_no_choice_drops_the_leaf() {
    let state = Vertex::<Tree>::State(Deep);
    let composite = Vertex::<Tree>::Composite(Inner);
    let history = Vertex::<Tree>::History(Inner);

    assert!(!retains_leaf::<Tree>(Some(Inner), &state));
    assert!(!retains_leaf::<Tree>(Some(Inner), &composite));
    assert!(!retains_leaf::<Tree>(Some(Inner), &history));
    assert!(!retains_leaf::<Tree>(Some(Inner), &Vertex::Terminate));
}

// MARK: Record at the exit of a choice

/// Offers `composite` to `record_departed` with the leaf `leaf` and returns the
/// slots of the store.
fn departed(leaf: &TreeState, composite: TreeComposite) -> Vec<(TreeComposite, TreeState)> {
    let mut slots = Slots::default();

    record_departed::<Tree>(&mut slots, leaf, composite);

    slots.0
}

#[test]
fn a_choice_records_the_leaf_in_a_composite_state_that_contains_it() {
    assert_eq!(departed(&Deep, Inner), vec![(Inner, Deep)]);
    assert_eq!(departed(&Deep, Outer), vec![(Outer, Deep)]);
}

#[test]
fn a_choice_records_nothing_in_a_composite_state_that_does_not_contain_the_leaf() {
    assert_eq!(departed(&Deep, Dock), vec![]);
    assert_eq!(departed(&TreeState::Near, Inner), vec![]);
}

#[test]
fn a_choice_records_nothing_in_a_composite_state_without_history() {
    assert_eq!(departed(&Only, Plain), vec![]);
    assert_eq!(departed(&Latch, Gate), vec![]);
}
