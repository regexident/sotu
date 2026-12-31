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
//!     Fork (composite, the initial target is the choice Pick)
//!     Relay (composite, the initial target is Burrow)
//!       Burrow (composite, the initial target is the choice Pick)
//!     Pipe (composite, the initial target is Duct)
//!       Duct (composite, the initial target is Fresh)
//!         Fresh
//!     Spin (composite, the initial target is Spin)
//!     Ping (composite, the initial target is Pong)
//!     Pong (composite, the initial target is Ping)
//!     Cache (composite, shallow history, the initial target is the choice Pick)
//!       Slot
//!       Void (final)
//!       Pocket (composite, the initial target is the choice Pick)
//!         Lint
//!     Tray (composite, deep history, default history target the choice Pick)
//!       Tab
//!       Gone (final)
//!   Dock (composite, shallow history, default history target Dockside)
//!     Dockside
//!     Berth
//!     Shut (final)
//!   Vault (composite, deep history, default history target Latch)
//!     Cell
//!     Gate (composite)
//!       Latch
//!       Locked (final)
//!   Plain (composite)
//!     Only
//! ```
//!
//! The store keeps the leaf of the last record for each composite state. It
//! accepts a record for each composite state, also for one without history, so
//! that a test sees which composite states the planner records for.

use core::cell::Cell;
use std::vec;
use std::vec::Vec;

use crate::planner::{Region, Resumption, record_step, restore, restore_record};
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
    Shut,
    Cell,
    Latch,
    Locked,
    Only,
    Fresh,
    Slot,
    Void,
    Lint,
    Tab,
    Gone,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
enum TreeComposite {
    Outer,
    Inner,
    Fork,
    Relay,
    Burrow,
    Pipe,
    Duct,
    Spin,
    Ping,
    Pong,
    Cache,
    Pocket,
    Tray,
    Dock,
    Vault,
    Gate,
    Plain,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
enum TreeChoice {
    Pick,
}

use TreeComposite::{
    Burrow, Cache, Dock, Duct, Fork, Gate, Inner, Outer, Ping, Pipe, Plain, Pocket, Pong, Relay,
    Spin, Tray, Vault,
};
use TreeState::{Deep, Idle, Latch, Lint, Only, Slot, Tab, Void};

/// The records of the slots, and the number of copies that the store gave.
#[derive(Default)]
struct Slots(Vec<(TreeComposite, TreeState)>, Cell<usize>);

impl HistoryStore<Tree> for Slots {
    fn record(&mut self, composite: TreeComposite, state: &TreeState) {
        self.0.retain(|(recorded, _)| *recorded != composite);
        self.0.push((composite, state.clone()));
    }

    fn get(&self, composite: TreeComposite) -> Option<&TreeState> {
        self.0
            .iter()
            .find(|(recorded, _)| *recorded == composite)
            .map(|(_, state)| state)
    }

    fn copy(&self, composite: TreeComposite) -> Option<TreeState> {
        let record = self.get(composite).cloned();

        self.1.set(self.1.get() + usize::from(record.is_some()));

        record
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
            Self::Dockside | Self::Berth | Self::Shut => Some(Dock),
            Self::Cell => Some(Vault),
            Self::Latch | Self::Locked => Some(Gate),
            Self::Only => Some(Plain),
            Self::Fresh => Some(Duct),
            Self::Slot | Self::Void => Some(Cache),
            Self::Lint => Some(Pocket),
            Self::Tab | Self::Gone => Some(Tray),
        }
    }

    fn kind(&self) -> StateKind {
        match self {
            Self::Closed
            | Self::Stop
            | Self::Done
            | Self::Shut
            | Self::Locked
            | Self::Void
            | Self::Gone => StateKind::Final,
            _ => StateKind::Simple,
        }
    }
}

impl CompositeNode<Tree> for TreeComposite {
    fn parent(self) -> Option<Self> {
        match self {
            Outer | Dock | Vault | Plain => None,
            Inner | Fork | Relay | Pipe | Spin | Ping | Pong | Cache | Tray => Some(Outer),
            Pocket => Some(Cache),
            Burrow => Some(Relay),
            Duct => Some(Pipe),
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
            Fork | Burrow | Cache | Pocket => Target::choice(TreeChoice::Pick),
            Tray => Target::state(Tab),
            Relay => Target::composite(Burrow),
            Pipe => Target::composite(Duct),
            Duct => Target::state(TreeState::Fresh),
            Spin => Target::composite(Spin),
            Ping => Target::composite(Pong),
            Pong => Target::composite(Ping),
        }
    }

    fn history(self) -> Option<HistoryKind> {
        match self {
            Outer | Dock | Cache => Some(HistoryKind::Shallow),
            Inner | Vault | Tray => Some(HistoryKind::Deep),
            Gate | Plain | Fork | Relay | Burrow | Pipe | Duct | Spin | Ping | Pong | Pocket => {
                None
            }
        }
    }

    fn history_default(self) -> Option<Target<Tree>> {
        match self {
            Dock => Some(Target::state(TreeState::Dockside)),
            Vault => Some(Target::state(Latch)),
            Tray => Some(Target::choice(TreeChoice::Pick)),
            _ => None,
        }
    }
}

/// Records `leaf` for a step whose first segment exits up to `boundary` and
/// goes to `target`, and returns the slots of the store.
fn recorded_for(
    leaf: &TreeState,
    boundary: Region<Tree>,
    target: &Vertex<Tree>,
) -> Vec<(TreeComposite, TreeState)> {
    let mut slots = Slots::default();

    record_step::<Tree>(&mut slots, leaf, boundary, target);

    slots.0
}

/// Records `leaf` for a step that goes to a state in the top region.
fn recorded(leaf: &TreeState, boundary: Region<Tree>) -> Vec<(TreeComposite, TreeState)> {
    recorded_for(leaf, boundary, &Vertex::State(Idle))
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

// MARK: Record for a choice

#[test]
fn a_step_to_a_choice_records_the_leaf_in_a_composite_state_that_the_first_segment_keeps() {
    let target = Vertex::<Tree>::Choice(TreeChoice::Pick);

    // `Outer` stays active during the first segment, and the choice can leave
    // it later.
    let slots = recorded_for(&Deep, Some(Inner), &target);

    assert_eq!(slots, vec![(Inner, Deep), (Outer, Deep)]);
}

#[test]
fn a_step_to_a_choice_records_in_each_composite_state_with_history_that_contains_the_leaf() {
    let target = Vertex::<Tree>::Choice(TreeChoice::Pick);

    assert_eq!(
        recorded_for(&Latch, Some(Gate), &target),
        vec![(Vault, Latch)]
    );
    assert_eq!(
        recorded_for(&TreeState::Near, Some(Outer), &target),
        vec![(Outer, TreeState::Near)]
    );
}

#[test]
fn a_step_to_a_choice_records_nothing_in_a_composite_state_without_history() {
    let target = Vertex::<Tree>::Choice(TreeChoice::Pick);

    assert_eq!(recorded_for(&Only, Some(Plain), &target), vec![]);
}

#[test]
fn no_target_records_anything_if_no_composite_state_that_contains_the_leaf_has_history() {
    let targets = [
        Vertex::<Tree>::Choice(TreeChoice::Pick),
        Vertex::<Tree>::History(Plain),
        Vertex::<Tree>::History(Dock),
        Vertex::<Tree>::Composite(Fork),
        Vertex::<Tree>::State(Idle),
    ];

    for target in &targets {
        assert_eq!(recorded_for(&Only, Some(Plain), target), vec![]);
        assert_eq!(recorded_for(&Only, None, target), vec![]);
    }
}

#[test]
fn a_step_to_a_choice_records_nothing_for_a_leaf_in_the_top_region() {
    let target = Vertex::<Tree>::Choice(TreeChoice::Pick);

    assert_eq!(recorded_for(&Idle, None, &target), vec![]);
}

#[test]
fn an_entry_that_ends_in_a_state_records_only_in_the_exited_composite_states() {
    let state = Vertex::<Tree>::State(TreeState::Spare);
    let composite = Vertex::<Tree>::Composite(Inner);

    assert_eq!(
        recorded_for(&Deep, Some(Inner), &state),
        vec![],
        "a state target keeps `Inner` and `Outer`"
    );
    assert_eq!(
        recorded_for(&Deep, Some(Outer), &composite),
        vec![(Inner, Deep)]
    );
}

// MARK: Record for a history target

#[test]
fn a_history_target_of_the_boundary_records_the_boundary_with_the_leaf() {
    let target = Vertex::<Tree>::History(Outer);

    // The step exits `Inner` and keeps `Outer`. The restoration that follows
    // reads the record of `Outer`.
    assert_eq!(
        recorded_for(&Deep, Some(Outer), &target),
        vec![(Inner, Deep), (Outer, Deep)]
    );
}

#[test]
fn a_history_target_of_the_boundary_records_it_once_if_no_composite_state_exits() {
    let target = Vertex::<Tree>::History(Inner);

    assert_eq!(
        recorded_for(&Deep, Some(Inner), &target),
        vec![(Inner, Deep)]
    );
}

#[test]
fn a_history_target_of_the_boundary_records_nothing_in_a_composite_state_without_history() {
    let target = Vertex::<Tree>::History(Gate);

    assert_eq!(recorded_for(&Latch, Some(Gate), &target), vec![]);
}

#[test]
fn a_history_target_of_a_composite_state_that_is_no_boundary_records_nothing_in_that_state() {
    let target = Vertex::<Tree>::History(Dock);

    // `Dock` does not contain the leaf, so the step does not record it. Its
    // slot is empty, and its default history target is a state.
    assert_eq!(
        recorded_for(&Deep, Some(Outer), &target),
        vec![(Inner, Deep)]
    );
    assert_eq!(recorded_for(&Idle, None, &target), vec![]);
}

#[test]
fn a_history_target_of_another_composite_state_records_all_only_if_its_entry_reaches_a_choice() {
    // Each case is a history target of a composite state that does not contain
    // the leaf, the record in its slot, and whether the entry that follows can
    // reach a choice. `Outer` stays active in the first segment, so it records
    // the leaf only in that case.
    let cases = [
        (Dock, None, false),
        (Dock, Some(TreeState::Berth), false),
        // A final state in the slot counts as an empty slot.
        (Dock, Some(TreeState::Shut), false),
        // The default history target of `Tray` is a choice.
        (Tray, None, true),
        (Tray, Some(TreeState::Gone), true),
        (Tray, Some(Tab), false),
        // The initial target of `Cache` is a choice.
        (Cache, None, true),
        (Cache, Some(Slot), false),
        // Shallow history enters `Pocket` by default, and its initial target is
        // a choice.
        (Cache, Some(Lint), true),
    ];

    for (composite, record, reaches_choice) in cases {
        let records: Vec<_> = record
            .clone()
            .map(|state| (composite, state))
            .into_iter()
            .collect();
        let mut slots = Slots(records.clone(), Cell::default());

        record_step::<Tree>(
            &mut slots,
            &TreeState::Near,
            Some(Outer),
            &Vertex::History(composite),
        );

        let mut expected = records;

        if reaches_choice {
            expected.push((Outer, TreeState::Near));
        }

        assert_eq!(slots.0, expected, "{composite:?} with {record:?}");
        assert_eq!(slots.1.get(), 0, "{composite:?} copies a record");
    }
}

// MARK: Record for an entry that reaches a choice

#[test]
fn a_composite_state_whose_initial_target_is_a_choice_records_the_composite_states_that_stay() {
    let target = Vertex::<Tree>::Composite(Fork);

    // The first segment keeps `Outer`, and the choice that the entry of `Fork`
    // reaches can leave it.
    assert_eq!(
        recorded_for(&Deep, Some(Outer), &target),
        vec![(Inner, Deep), (Outer, Deep)]
    );
    assert_eq!(recorded_for(&Idle, None, &target), vec![]);
}

#[test]
fn a_chain_of_initial_targets_that_ends_at_a_choice_records_the_composite_states_that_stay() {
    // `Relay` enters `Burrow`, and the initial target of `Burrow` is a choice.
    let target = Vertex::<Tree>::Composite(Relay);

    assert_eq!(
        recorded_for(&Deep, Some(Outer), &target),
        vec![(Inner, Deep), (Outer, Deep)]
    );
}

#[test]
fn a_chain_of_initial_targets_that_ends_at_a_state_records_only_the_exited_composite_states() {
    // `Pipe` enters `Duct`, and the initial target of `Duct` is a state.
    let target = Vertex::<Tree>::Composite(Pipe);

    assert_eq!(
        recorded_for(&Deep, Some(Outer), &target),
        vec![(Inner, Deep)]
    );
}

#[test]
fn an_initial_target_that_names_its_own_composite_state_ends_the_walk_and_records_all() {
    let target = Vertex::<Tree>::Composite(Spin);

    assert_eq!(
        recorded_for(&Deep, Some(Outer), &target),
        vec![(Inner, Deep), (Outer, Deep)]
    );
}

#[test]
fn initial_targets_that_name_each_other_end_the_walk_and_record_all() {
    // `Ping` enters `Pong`, which is not inside `Ping`, and `Pong` enters `Ping`.
    let target = Vertex::<Tree>::Composite(Ping);

    assert_eq!(
        recorded_for(&Deep, Some(Outer), &target),
        vec![(Inner, Deep), (Outer, Deep)]
    );
}

// MARK: Record for a history target that reaches a choice

#[test]
fn a_history_target_whose_restoration_takes_an_initial_choice_records_the_composite_states_that_stay()
 {
    let target = Vertex::<Tree>::History(Cache);

    // The leaf is a final state directly in `Cache`, so the restoration enters
    // the initial target of `Cache`, which is a choice.
    assert_eq!(
        recorded_for(&Void, Some(Cache), &target),
        vec![(Cache, Void), (Outer, Void)]
    );
}

#[test]
fn a_history_target_whose_restoration_takes_a_default_history_choice_records_the_composite_states_that_stay()
 {
    let target = Vertex::<Tree>::History(Tray);

    assert_eq!(
        recorded_for(&TreeState::Gone, Some(Tray), &target),
        vec![(Tray, TreeState::Gone), (Outer, TreeState::Gone)]
    );
}

#[test]
fn a_history_target_whose_restoration_enters_a_composite_state_with_an_initial_choice_records_all()
{
    let target = Vertex::<Tree>::History(Cache);

    // Shallow history enters `Pocket` by default, and its initial target is a
    // choice.
    assert_eq!(
        recorded_for(&Lint, Some(Cache), &target),
        vec![(Cache, Lint), (Outer, Lint)]
    );
}

#[test]
fn a_history_target_whose_restoration_enters_the_leaf_records_only_the_boundary() {
    // The initial target of `Cache` and the default history target of `Tray`
    // are choices, but the restoration enters the recorded leaf and does not
    // use them.
    assert_eq!(
        recorded_for(&Slot, Some(Cache), &Vertex::<Tree>::History(Cache)),
        vec![(Cache, Slot)]
    );
    assert_eq!(
        recorded_for(&Tab, Some(Tray), &Vertex::<Tree>::History(Tray)),
        vec![(Tray, Tab)]
    );
}

#[test]
fn a_history_target_of_a_composite_state_that_the_step_exits_reads_the_record_of_the_exit() {
    let target = Vertex::<Tree>::History(Cache);

    // `Cache` is no boundary. The first segment exits it and records the leaf,
    // and the restoration reads this record.
    assert_eq!(
        recorded_for(&Slot, Some(Outer), &target),
        vec![(Cache, Slot)]
    );
    assert_eq!(
        recorded_for(&Void, Some(Outer), &target),
        vec![(Cache, Void), (Outer, Void)]
    );
}

// MARK: Restore

/// The vertex that a restored target names.
#[derive(Clone, Eq, PartialEq, Debug)]
enum Entered {
    State(TreeState),
    Composite(TreeComposite),
}

/// Restores the history of `composite` from `slots` and returns the target.
/// `Tree` has no submachine state, so no restoration enters a child.
fn restored_target(composite: TreeComposite, slots: &mut Slots) -> Target<Tree> {
    match restore::<Tree>(composite, slots) {
        Resumption::Target(target) => target,
        Resumption::Child(_) => panic!("the restoration enters a child"),
    }
}

/// Restores the history of `composite` from a store that holds `records` and
/// returns what the segment enters.
fn restored(composite: TreeComposite, records: &[(TreeComposite, TreeState)]) -> Entered {
    let mut slots = Slots(records.to_vec(), Cell::default());
    let target = restored_target(composite, &mut slots);

    entered(&target)
}

/// Returns the vertex that `target` names.
fn entered(target: &Target<Tree>) -> Entered {
    match target.vertex() {
        Vertex::State(state) => Entered::State(state.clone()),
        Vertex::Composite(composite) => Entered::Composite(*composite),
        _ => panic!("the target is neither a state nor a composite state"),
    }
}

#[test]
fn an_empty_slot_without_a_default_target_enters_the_initial_target() {
    assert_eq!(restored(Outer, &[]), Entered::State(TreeState::Near));
    assert_eq!(restored(Inner, &[]), Entered::State(Deep));
}

#[test]
fn an_empty_slot_with_a_default_target_enters_the_default_target() {
    assert_eq!(restored(Dock, &[]), Entered::State(TreeState::Dockside));
    assert_eq!(restored(Vault, &[]), Entered::State(Latch));
}

#[test]
fn a_final_leaf_directly_in_the_composite_state_enters_the_default_target() {
    let shallow = restored(Dock, &[(Dock, TreeState::Shut)]);
    let shallow_without_default = restored(Outer, &[(Outer, TreeState::Stop)]);
    let deep_without_default = restored(Inner, &[(Inner, TreeState::Done)]);

    assert_eq!(shallow, Entered::State(TreeState::Dockside));
    assert_eq!(shallow_without_default, Entered::State(TreeState::Near));
    assert_eq!(deep_without_default, Entered::State(Deep));
}

#[test]
fn shallow_history_restores_a_simple_leaf_directly_in_the_composite_state() {
    assert_eq!(
        restored(Dock, &[(Dock, TreeState::Berth)]),
        Entered::State(TreeState::Berth)
    );
    assert_eq!(
        restored(Outer, &[(Outer, TreeState::Near)]),
        Entered::State(TreeState::Near)
    );
}

#[test]
fn shallow_history_enters_the_composite_state_above_a_deeper_leaf_by_default() {
    assert_eq!(
        restored(Outer, &[(Outer, TreeState::Spare)]),
        Entered::Composite(Inner)
    );
}

#[test]
fn shallow_history_enters_the_composite_state_above_a_final_leaf_that_is_deeper_by_default() {
    assert_eq!(
        restored(Outer, &[(Outer, TreeState::Done)]),
        Entered::Composite(Inner)
    );
}

#[test]
fn deep_history_restores_the_leaf_whatever_its_depth() {
    assert_eq!(
        restored(Inner, &[(Inner, TreeState::Spare)]),
        Entered::State(TreeState::Spare)
    );
    assert_eq!(
        restored(Vault, &[(Vault, TreeState::Latch)]),
        Entered::State(Latch)
    );
}

#[test]
fn deep_history_enters_the_composite_state_of_a_deeper_final_leaf_by_default() {
    assert_eq!(
        restored(Vault, &[(Vault, TreeState::Locked)]),
        Entered::Composite(Gate)
    );
}

#[test]
fn a_restore_of_the_leaf_copies_the_record_and_leaves_it_in_the_slot() {
    let records = vec![(Dock, TreeState::Berth), (Outer, TreeState::Near)];
    let mut slots = Slots(records.clone(), Cell::default());

    let first = restored_target(Dock, &mut slots);
    let second = restored_target(Dock, &mut slots);

    assert!(matches!(first.vertex(), Vertex::State(TreeState::Berth)));
    assert!(matches!(second.vertex(), Vertex::State(TreeState::Berth)));
    assert_eq!(slots.0, records);
    assert_eq!(slots.1.get(), 2);
}

#[test]
fn a_restore_that_enters_a_composite_state_by_default_makes_no_copy() {
    let mut slots = Slots(vec![(Outer, Deep)], Cell::default());

    let target = restored_target(Outer, &mut slots);

    assert!(matches!(target.vertex(), Vertex::Composite(Inner)));
    assert_eq!(slots.1.get(), 0);
}

#[test]
fn the_record_of_another_composite_state_is_not_used() {
    assert_eq!(
        restored(Dock, &[(Outer, TreeState::Near)]),
        Entered::State(TreeState::Dockside)
    );
}

#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "needs a composite state that has history")]
fn a_composite_state_without_history_asserts_in_a_debug_build() {
    restored(Plain, &[]);
}

#[cfg(not(debug_assertions))]
#[test]
fn a_composite_state_without_history_enters_the_initial_target_in_a_release_build() {
    assert_eq!(restored(Plain, &[]), Entered::State(Only));
}

#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "records a leaf that it contains")]
fn a_record_of_a_leaf_outside_the_composite_state_asserts_in_a_debug_build() {
    restored(Dock, &[(Dock, Deep)]);
}

#[cfg(not(debug_assertions))]
#[test]
fn a_record_of_a_leaf_outside_the_composite_state_enters_the_default_target_in_a_release_build() {
    assert_eq!(
        restored(Dock, &[(Dock, Deep)]),
        Entered::State(TreeState::Dockside)
    );
}

// MARK: Restore the record of a child

/// Returns what a child enters if it enters at the record `leaf`.
fn restored_record(leaf: TreeState) -> Entered {
    match restore_record::<Tree>(leaf) {
        Resumption::Target(target) => entered(&target),
        Resumption::Child(_) => panic!("the restoration enters a child"),
    }
}

#[test]
fn a_record_that_is_a_final_state_enters_its_region_by_default() {
    assert_eq!(restored_record(TreeState::Closed), Entered::State(Idle));
    assert_eq!(restored_record(TreeState::Stop), Entered::Composite(Outer));
    assert_eq!(restored_record(TreeState::Done), Entered::Composite(Inner));
}
