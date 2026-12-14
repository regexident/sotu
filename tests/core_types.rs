mod common;

use common::bytes::{Bytes, Words};
use sotu::private::{
    EntryStep, ExitProgress, Mounts, composite_target, entry_target, lift_target, target_parts,
};
use sotu::{Machine, Outcome, StateOrSuperstate, StateTarget, SubmachineNode, Target};
use test_strategy::proptest;

#[test]
fn state_or_superstate_from_superstate_reference() {
    let superstate = 7u8;
    let node: StateOrSuperstate<'_, u16, u8> = (&superstate).into();

    assert_eq!(node, StateOrSuperstate::Superstate(&7u8));
    assert_ne!(node, StateOrSuperstate::State(&7u16));
}

#[proptest]
fn outcome_equality_follows_payload(first: u8, second: u8) {
    proptest::prop_assert_eq!(
        Outcome::<Bytes>::Transition(StateTarget::new(first).into(), ())
            == Outcome::Transition(StateTarget::new(second).into(), ()),
        first == second
    );
    proptest::prop_assert_eq!(
        Outcome::<Bytes>::LocalTransition(StateTarget::new(first).into(), ())
            == Outcome::LocalTransition(StateTarget::new(second).into(), ()),
        first == second
    );
    proptest::prop_assert_eq!(
        Outcome::<Bytes>::Transition(Target::ExitPoint(first), ())
            == Outcome::Transition(Target::ExitPoint(second), ()),
        first == second
    );
    proptest::prop_assert_ne!(
        Outcome::<Bytes>::Transition(StateTarget::new(first).into(), ()),
        Outcome::LocalTransition(StateTarget::new(first).into(), ())
    );
}

#[test]
fn outcome_is_copy_and_hashable() {
    let outcome: Outcome<Bytes> = Outcome::Transition(StateTarget::new(3).into(), ());
    let copied = outcome;

    assert_eq!(outcome, copied);

    let set: std::collections::HashSet<_> = [
        Outcome::<Bytes>::Handled,
        Outcome::Super,
        Outcome::Transition(StateTarget::new(1).into(), ()),
        Outcome::Transition(StateTarget::new(1).into(), ()),
    ]
    .into_iter()
    .collect();

    assert_eq!(set.len(), 3);
}

#[test]
fn submachine_node_equality() {
    assert_eq!(SubmachineNode::<u8>::Inner(3), SubmachineNode::Inner(3));
    assert_ne!(SubmachineNode::<u8>::Mount, SubmachineNode::Inner(3));
    assert_eq!(SubmachineNode::<u8>::Mount, SubmachineNode::Mount);
}

#[test]
fn prelude_exposes_outcome_variants() {
    use sotu::prelude::*;

    let outcomes: [Outcome<Bytes>; 4] = [
        Handled,
        Super,
        Transition(StateTarget::new(1).into(), ()),
        LocalTransition(StateTarget::new(2).into(), ()),
    ];

    assert_eq!(
        outcomes[2],
        Outcome::Transition(StateTarget::new(1).into(), ())
    );
    assert_eq!(
        outcomes[3],
        Outcome::LocalTransition(StateTarget::new(2).into(), ())
    );
}

#[test]
fn state_target_from_leaf_exposes_leaf() {
    assert_eq!(StateTarget::<Bytes>::new(7).leaf(), &7u8);
    assert_eq!(StateTarget::<Bytes>::new(7).into_leaf(), 7u8);
}

#[test]
fn target_conversions_agree_through_prelude() {
    // Both `Target` and `StateTarget` resolve through the prelude only.
    use sotu::prelude::*;

    fn convert(leaf: u8) -> [Target<Bytes>; 2] {
        [
            Target::State(StateTarget::new(leaf)),
            StateTarget::new(leaf).into(),
        ]
    }

    assert_eq!(
        convert(3),
        [
            Target::State(StateTarget::new(3)),
            Target::State(StateTarget::new(3))
        ]
    );
    assert_ne!(
        Target::<Bytes>::ExitPoint(3),
        Target::State(StateTarget::new(3))
    );
}

#[test]
fn termination_exposes_exit_point_only_when_exited() {
    // `Termination` resolves through the prelude only.
    use sotu::prelude::*;

    assert_eq!(Termination::<u8>::Exited(7).exit_point(), Some(&7));
    assert_eq!(Termination::<u8>::Terminated.exit_point(), None);
    assert_eq!(Termination::<u8>::Exited(7).into_exit_point(), Some(7));
    assert_eq!(Termination::<u8>::Terminated.into_exit_point(), None);
}

#[cfg(feature = "serde")]
#[test]
fn termination_serializes_externally_tagged() -> Result<(), serde_json::Error> {
    use sotu::Termination;

    assert_eq!(
        serde_json::to_value(Termination::<u8>::Exited(3))?,
        serde_json::json!({ "Exited": 3 })
    );
    assert_eq!(
        serde_json::to_value(Termination::<u8>::Terminated)?,
        serde_json::json!("Terminated")
    );
    assert_eq!(
        serde_json::from_value::<Termination<u8>>(serde_json::json!({ "Exited": 3 }))?,
        Termination::Exited(3)
    );
    assert_eq!(
        serde_json::from_value::<Termination<u8>>(serde_json::json!("Terminated"))?,
        Termination::Terminated
    );

    Ok(())
}

#[cfg(feature = "serde")]
#[test]
fn termination_completed_serializes_as_a_string() -> Result<(), serde_json::Error> {
    use sotu::Termination;

    assert_eq!(
        serde_json::to_value(Termination::<u8>::Completed)?,
        serde_json::json!("Completed")
    );
    assert_eq!(
        serde_json::from_value::<Termination<u8>>(serde_json::json!("Completed"))?,
        Termination::Completed
    );

    Ok(())
}

#[test]
fn state_targets_naming_different_vertices_differ() {
    assert_ne!(composite_target::<Bytes>(3, 1), StateTarget::new(3));
    assert_ne!(
        composite_target::<Bytes>(3, 1),
        composite_target::<Bytes>(3, 2)
    );
    assert_eq!(
        composite_target::<Bytes>(3, 1),
        composite_target::<Bytes>(3, 1)
    );
    assert_eq!(composite_target::<Bytes>(3, 1).leaf(), &3u8);
}

#[test]
fn lift_target_shifts_composite_vertices_by_mount_depth() {
    assert_eq!(
        lift_target::<Bytes, Words>(composite_target::<Bytes>(3, 2), u16::from, 3, |()| ()),
        composite_target::<Words>(3, 5)
    );
    assert_eq!(
        lift_target::<Bytes, Words>(StateTarget::new(3), u16::from, 3, |()| ()),
        StateTarget::<Words>::new(3)
    );
}

/// A machine whose targets carry a number as their entry record.
struct Tagged;

struct TaggedMounts;

impl Machine for Tagged {
    type State = u8;
    type Event = ();
    type Context<'ctx, 'data: 'ctx> = ();
    type ExitPoint = u8;
    type Effect = ();
    type Mounts = TaggedMounts;

    fn initial() -> StateTarget<Self> {
        StateTarget::new(0)
    }
}

impl Mounts<Tagged> for TaggedMounts {
    type Exits = ();
    type Entries = u8;

    fn exits(_effect: ()) {}

    fn empty_exits() {}

    fn own_effect(_exits: &()) -> Option<&()> {
        None
    }

    fn clear_own_effect(_exits: &mut ()) {}

    fn has_due_exit(_exits: &(), _progress: ExitProgress) -> bool {
        false
    }

    fn is_spent(_exits: &()) -> bool {
        true
    }

    fn no_entries() -> u8 {
        0
    }

    fn has_no_entries(entries: &u8) -> bool {
        *entries == 0
    }

    fn entry_step(_entries: &u8, _depth: usize, _vertex: usize, _leaf: usize) -> EntryStep {
        EntryStep::Nothing
    }
}

#[test]
fn lift_target_wraps_a_non_empty_entry_record_of_the_child() {
    assert_eq!(
        target_parts(lift_target::<Tagged, Tagged>(
            entry_target::<Tagged>(3, 2, 7),
            |leaf| leaf + 1,
            3,
            |entries| entries + 10,
        )),
        (4, Some(5), 17)
    );
}

#[test]
fn lift_target_leaves_an_empty_entry_record_unwrapped() {
    assert_eq!(
        lift_target::<Tagged, Tagged>(
            composite_target::<Tagged>(3, 2),
            |leaf| leaf,
            3,
            |entries| entries + 10,
        ),
        composite_target::<Tagged>(3, 5)
    );
    assert_eq!(
        lift_target::<Tagged, Tagged>(StateTarget::new(3), |leaf| leaf, 3, |entries| entries + 10),
        StateTarget::<Tagged>::new(3)
    );
}

#[test]
fn state_targets_carrying_different_entry_records_differ() {
    assert_ne!(
        entry_target::<Tagged>(3, 1, 7),
        entry_target::<Tagged>(3, 1, 8)
    );
    assert_eq!(
        entry_target::<Tagged>(3, 1, 7),
        entry_target::<Tagged>(3, 1, 7).clone()
    );
    assert_eq!(
        composite_target::<Tagged>(3, 1),
        entry_target::<Tagged>(3, 1, 0)
    );
    assert_eq!(
        format!("{:?}", entry_target::<Tagged>(3, 1, 7)),
        "StateTarget { leaf: 3, vertex: Composite { depth: 1 }, entries: 7 }"
    );
    assert_eq!(
        format!("{:?}", composite_target::<Tagged>(3, 1)),
        "StateTarget { leaf: 3, vertex: Composite { depth: 1 } }"
    );
}
