use crate::tests::{Resolved, Washer, WasherComposite, WasherState, resolve};
use crate::{
    CompositeNode, HistoryKind, HistoryStore, Machine, Never, StateKind, StateNode, Target,
};

/// Collects the composite states that contain `state`, innermost first.
fn ancestors<M: Machine>(state: &M::State) -> [Option<M::CompositeState>; 4] {
    let mut chain = [None; 4];
    let mut next = state.parent();
    let mut index = 0;

    while let Some(composite) = next {
        chain[index] = Some(composite);
        next = composite.parent();
        index += 1;
    }

    chain
}

#[test]
fn parent_chain_of_nested_leaf_runs_from_inner_to_outer_composite() {
    let chain = ancestors::<Washer>(&WasherState::Rinsing);

    assert_eq!(
        chain,
        [
            Some(WasherComposite::Cycle),
            Some(WasherComposite::Active),
            None,
            None,
        ]
    );
}

#[test]
fn parent_chain_of_leaf_in_composite_has_one_entry() {
    let chain = ancestors::<Washer>(&WasherState::Washing { cycles: 3 });

    assert_eq!(chain, [Some(WasherComposite::Active), None, None, None]);
}

#[test]
fn parent_chain_of_leaf_in_top_region_is_empty() {
    let chain = ancestors::<Washer>(&WasherState::Idle);

    assert_eq!(chain, [None; 4]);
}

// sotu[verify am.final-state]
#[test]
fn state_kinds_follow_the_declared_vertex_kind() {
    assert_eq!(WasherState::Idle.kind(), StateKind::Simple);
    assert_eq!(WasherState::Dryer.kind(), StateKind::Submachine);
    assert_eq!(WasherState::Finished.kind(), StateKind::Final);
}

// sotu[verify history.kind]
#[test]
fn composite_nodes_report_history_and_initial_targets() {
    let active = WasherComposite::Active;
    let cycle = WasherComposite::Cycle;

    assert_eq!(active.history(), Some(HistoryKind::Deep));
    assert_eq!(cycle.history(), None);
    assert_eq!(
        resolve(&active.initial()),
        Resolved::State(WasherState::Washing { cycles: 0 })
    );
    assert_eq!(
        resolve(&cycle.initial()),
        Resolved::State(WasherState::Rinsing)
    );
    assert_eq!(
        active.history_default().as_ref().map(resolve),
        Some(Resolved::State(WasherState::Dryer))
    );
    assert!(cycle.history_default().is_none());
}

/// A machine that uses `Never` and `()` for every feature it lacks.
struct Flat;

#[derive(Clone, Eq, PartialEq, Debug)]
enum FlatState {
    Only,
}

impl Machine for Flat {
    type State = FlatState;
    type CompositeState = Never;
    type Choice = Never;
    type SubmachineEntry = Never;
    type History = ();
    type Event = ();
    type Context<'ctx, 'data: 'ctx> = ();
    type Effect = Never;
    type Error = Never;
    type EntryPoint = Never;
    type ExitPoint = Never;

    fn initial() -> Target<Self> {
        Target::state(FlatState::Only)
    }

    fn entry_point(entry_point: Never) -> Target<Self> {
        match entry_point {}
    }

    fn choice_parent(choice: &Never) -> Option<Never> {
        match *choice {}
    }
}

impl StateNode<Flat> for FlatState {
    fn parent(&self) -> Option<Never> {
        None
    }

    fn kind(&self) -> StateKind {
        StateKind::Simple
    }
}

#[test]
fn flat_machine_has_no_composite_ancestors() {
    let chain = ancestors::<Flat>(&FlatState::Only);

    assert_eq!(chain, [None; 4]);
}

#[test]
fn unit_history_store_records_nothing_and_takes_nothing() {
    let mut store = ();

    HistoryStore::<Washer>::record(&mut store, WasherComposite::Active, &WasherState::Rinsing);

    assert_eq!(
        HistoryStore::<Washer>::get(&store, WasherComposite::Active),
        None
    );
    assert_eq!(
        HistoryStore::<Washer>::copy(&store, WasherComposite::Active),
        None
    );
    assert_eq!(
        HistoryStore::<Washer>::take(&mut store, WasherComposite::Active),
        None
    );
}

// MARK: Default hooks of a machine without submachine states

#[test]
fn default_reset_of_submachines_does_nothing_and_does_not_assert() {
    let mut machine = Flat;

    machine.reset_submachines();
}

#[cfg(debug_assertions)]
#[test]
#[should_panic(
    expected = "a machine with submachine states needs the function `discard_submachine`"
)]
fn default_discard_of_a_submachine_asserts_in_a_debug_build() {
    let mut machine = Washer;

    machine.discard_submachine(&WasherState::Dryer);
}

#[cfg(not(debug_assertions))]
#[test]
fn default_discard_of_a_submachine_does_nothing_in_a_release_build() {
    let mut machine = Washer;

    machine.discard_submachine(&WasherState::Dryer);
}
