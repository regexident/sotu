use sotu::private::{composite_target, lift_target};
use sotu::{Outcome, StateOrSuperstate, SubmachineNode, Target};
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
        Outcome::<u8, u8>::Transition(first.into()) == Outcome::Transition(second.into()),
        first == second
    );
    proptest::prop_assert_eq!(
        Outcome::<u8, u8>::LocalTransition(first.into()) == Outcome::LocalTransition(second.into()),
        first == second
    );
    proptest::prop_assert_eq!(
        Outcome::<u8, u8>::Transition(Target::ExitPoint(first))
            == Outcome::Transition(Target::ExitPoint(second)),
        first == second
    );
    proptest::prop_assert_ne!(
        Outcome::<u8, u8>::Transition(first.into()),
        Outcome::LocalTransition(first.into())
    );
}

#[test]
fn outcome_is_copy_and_hashable() {
    let outcome: Outcome<u8> = Outcome::Transition(3.into());
    let copied = outcome;

    assert_eq!(outcome, copied);

    let set: std::collections::HashSet<_> = [
        Outcome::<u8>::Handled,
        Outcome::Super,
        Outcome::Transition(1.into()),
        Outcome::Transition(1.into()),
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

    let outcomes: [Outcome<u8>; 4] = [
        Handled,
        Super,
        Transition(1.into()),
        LocalTransition(2.into()),
    ];

    assert_eq!(outcomes[2], Outcome::Transition(1.into()));
    assert_eq!(outcomes[3], Outcome::LocalTransition(2.into()));
}

#[test]
fn state_target_from_leaf_exposes_leaf() {
    use sotu::StateTarget;

    assert_eq!(StateTarget::from(7u8).leaf(), &7u8);
    assert_eq!(StateTarget::from(7u8).into_leaf(), 7u8);
}

#[test]
fn target_conversions_agree_through_prelude() {
    // Both `Target` and `StateTarget` resolve through the prelude only.
    use sotu::prelude::*;

    fn convert<S: Copy, X>(leaf: S) -> [Target<S, X>; 2] {
        [leaf.into(), StateTarget::from(leaf).into()]
    }

    assert_eq!(
        convert::<u8, u8>(3),
        [
            Target::State(StateTarget::from(3)),
            Target::State(StateTarget::from(3))
        ]
    );
    assert_ne!(
        Target::<u8, u8>::ExitPoint(3),
        Target::State(StateTarget::from(3))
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

#[test]
fn state_targets_naming_different_vertices_differ() {
    use sotu::StateTarget;

    assert_ne!(composite_target(3u8, 1), StateTarget::from(3u8));
    assert_ne!(composite_target(3u8, 1), composite_target(3u8, 2));
    assert_eq!(composite_target(3u8, 1), composite_target(3u8, 1));
    assert_eq!(composite_target(3u8, 1).leaf(), &3u8);
}

#[test]
fn lift_target_shifts_composite_vertices_by_mount_depth() {
    use sotu::StateTarget;

    assert_eq!(
        lift_target(composite_target(3u8, 2), u16::from, 3),
        composite_target(3u16, 5)
    );
    assert_eq!(
        lift_target(StateTarget::from(3u8), u16::from, 3),
        StateTarget::from(3u16)
    );
}
