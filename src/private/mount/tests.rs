use super::fixtures::{
    Frame, FrameMountLeft, FrameMountRight, FrameState, Latch, LatchDone, LatchEntry, LatchState,
    PinState,
};
use super::*;
use crate::outcome::Vertex;
use crate::private::{NodeOutcome, TransitionKind};

type FrameMounts = (FrameMountLeft, (FrameMountRight, ()));

type FrameExits = <FrameMounts as Mounts<Frame>>::Exits;

type FrameEntries = <FrameMounts as Mounts<Frame>>::Entries;

#[test]
fn route_injects_by_position() {
    let left = <First as Route<Frame, FrameMountLeft, FrameMounts>>::inner_exits(MountExits {
        own: Some(1),
        inner: None,
    });
    let right =
        <Next<First> as Route<Frame, FrameMountRight, FrameMounts>>::inner_exits(MountExits {
            own: Some(1),
            inner: None,
        });

    assert_eq!(
        left,
        RecordSum::Here(MountExits {
            own: Some(1),
            inner: None
        })
    );
    assert_eq!(
        right,
        RecordSum::There(RecordSum::Here(MountExits {
            own: Some(1),
            inner: None
        }))
    );
}

/// The record of `Frame` that holds an effect of the right `Latch`, which
/// in turn holds `grandchild` for its `Pin`.
fn nested_exits(grandchild: Option<u8>) -> FrameExits {
    MountExits {
        own: None,
        inner: Some(RecordSum::There(RecordSum::Here(MountExits {
            own: Some(16),
            inner: Some(RecordSum::Here(grandchild)),
        }))),
    }
}

#[test]
fn nested_exit_is_due_by_progress() {
    let progress = |active_depth| ExitProgress {
        active_depth,
        boundary_depth: 0,
        outermost: true,
    };
    let full = nested_exits(Some(8));
    let without_grandchild = nested_exits(None);

    assert!(!<FrameMounts as Mounts<Frame>>::has_due_exit(
        &full,
        progress(4)
    ));
    assert!(<FrameMounts as Mounts<Frame>>::has_due_exit(
        &full,
        progress(3)
    ));
    assert!(!<FrameMounts as Mounts<Frame>>::has_due_exit(
        &without_grandchild,
        progress(3)
    ));
    assert!(<FrameMounts as Mounts<Frame>>::has_due_exit(
        &without_grandchild,
        progress(2)
    ));
}

#[test]
fn nested_exit_follows_the_boundary_of_the_outermost_effect() {
    let progress = |active_depth, boundary_depth, outermost| ExitProgress {
        active_depth,
        boundary_depth,
        outermost,
    };
    let record = nested_exits(None);

    // The right mount node is not active yet, so nothing of it is due.
    assert!(!<FrameMounts as Mounts<Frame>>::has_due_exit(
        &record,
        progress(1, 0, true)
    ));

    // The effect of the right `Latch` is the outermost one and is due once
    // its level is the deepest one that stays active.
    assert!(<FrameMounts as Mounts<Frame>>::has_due_exit(
        &record,
        progress(3, 3, true)
    ));

    // An effect of an enclosing transition is outermost instead, so it
    // is not due before the `Latch` is exited entirely.
    assert!(!<FrameMounts as Mounts<Frame>>::has_due_exit(
        &record,
        progress(3, 3, false)
    ));
}

#[test]
fn nested_record_is_spent() {
    let spent = MountExits {
        own: None,
        inner: Some(RecordSum::There(RecordSum::Here(MountExits {
            own: None,
            inner: Some(RecordSum::Here(None)),
        }))),
    };

    assert!(!<FrameMounts as Mounts<Frame>>::is_spent(&nested_exits(
        Some(8)
    )));
    assert!(<FrameMounts as Mounts<Frame>>::is_spent(&spent));
    assert!(<FrameMounts as Mounts<Frame>>::is_spent(
        &<FrameMounts as Mounts<Frame>>::empty_exits()
    ));
    assert!(!<FrameMounts as Mounts<Frame>>::is_spent(
        &<FrameMounts as Mounts<Frame>>::exits(32)
    ));
}

/// The entry record of `Frame` that carries `outer` for the right `Latch`
/// and `inner` for the `Pin` below it, and that names `vertex` in the
/// right `Latch`.
fn nested_entries(outer: Option<u16>, inner: Option<u8>, vertex: Vertex) -> FrameEntries {
    Some(RecordSum::There(RecordSum::Here(MountEntry {
        effect: outer,
        vertex: EntryVertex::Named(vertex),
        inner: Some(RecordSum::Here(MountEntry {
            effect: inner,
            vertex: EntryVertex::Inherit,
            inner: (),
        })),
    })))
}

#[test]
fn nested_entry_steps() {
    let step = |entries: &FrameEntries, depth| {
        <FrameMounts as Mounts<Frame>>::entry_step(entries, depth, 2, 4)
    };
    let vertex = Vertex::Composite { depth: 1 };
    let carried = nested_entries(Some(5), Some(3), vertex);
    let initial = nested_entries(None, None, vertex);

    assert_eq!(step(&carried, 1), EntryStep::Nothing);
    assert_eq!(step(&carried, 2), EntryStep::EntryEffect);
    assert_eq!(step(&carried, 3), EntryStep::EntryEffect);
    assert_eq!(step(&initial, 2), EntryStep::InitialEffect);
    assert_eq!(step(&initial, 3), EntryStep::InitialEffect);
    assert_eq!(step(&None, 2), EntryStep::InitialEffect);

    // An effect of the mount node does not run at a level below it.
    assert_eq!(
        step(&nested_entries(Some(5), None, vertex), 3),
        EntryStep::InitialEffect
    );

    // The vertex that the entry names inside the mounted machine applies
    // instead of the vertex of the whole target.
    assert_eq!(
        step(
            &nested_entries(None, None, Vertex::Composite { depth: 2 }),
            3
        ),
        EntryStep::Nothing
    );
}

#[test]
fn entries_merge_per_mount() {
    let right = |effect, vertex, inner| {
        Some(RecordSum::There(RecordSum::Here(MountEntry {
            effect,
            vertex,
            inner,
        })))
    };
    let added: FrameEntries = right(
        None,
        EntryVertex::Inherit,
        Some(RecordSum::Here(MountEntry {
            effect: Some(3),
            vertex: EntryVertex::Inherit,
            inner: (),
        })),
    );

    // Both records hold the right mount: the inner records merge and the
    // current effect and vertex stay.
    let mut current: FrameEntries = right(Some(5), EntryVertex::Named(Vertex::Leaf), None);

    <FrameMounts as Mounts<Frame>>::merge_entries(&mut current, added);

    assert_eq!(
        current,
        right(
            Some(5),
            EntryVertex::Named(Vertex::Leaf),
            Some(RecordSum::Here(MountEntry {
                effect: Some(3),
                vertex: EntryVertex::Inherit,
                inner: (),
            }))
        )
    );

    // The records hold different mounts: nothing merges.
    let left: FrameEntries = Some(RecordSum::Here(MountEntry {
        effect: Some(9),
        vertex: EntryVertex::Inherit,
        inner: None,
    }));
    let mut current = left;
    let added: FrameEntries = right(
        None,
        EntryVertex::Inherit,
        Some(RecordSum::Here(MountEntry {
            effect: Some(3),
            vertex: EntryVertex::Inherit,
            inner: (),
        })),
    );

    <FrameMounts as Mounts<Frame>>::merge_entries(&mut current, added);

    assert_eq!(current, left);

    // An empty record takes the added one.
    let mut current: FrameEntries = None;

    <FrameMounts as Mounts<Frame>>::merge_entries(&mut current, added);

    assert_eq!(current, added);
}

/// The record of `Frame` that holds `own` of the right `Latch`.
fn right_exits(own: u16) -> FrameExits {
    MountExits {
        own: None,
        inner: Some(RecordSum::There(RecordSum::Here(MountExits {
            own: Some(own),
            inner: None,
        }))),
    }
}

#[test]
fn lift_every_variant() {
    let lift = |outcome: NodeOutcome<Latch>| outcome.lift::<Frame, FrameMountRight>();
    let held = || LatchState::Held(PinState::Idle);
    let right = || FrameState::Right(held());
    let latch_exits = || MountExits {
        own: Some(16),
        inner: None,
    };

    assert_eq!(lift(NodeOutcome::Handled), Ok(NodeOutcome::Handled));
    assert_eq!(lift(NodeOutcome::Super), Ok(NodeOutcome::Super));
    assert_eq!(
        lift(NodeOutcome::DeferToMount { mount_offset: 3 }),
        Ok(NodeOutcome::DeferToMount { mount_offset: 3 })
    );
    assert_eq!(
        lift(NodeOutcome::Transition {
            target: StateTarget::new(held()),
            kind: TransitionKind::External,
            handler_offset: 1,
            exits: latch_exits(),
        }),
        Ok(NodeOutcome::Transition {
            target: StateTarget::new(right()),
            kind: TransitionKind::External,
            handler_offset: 1,
            exits: right_exits(16),
        })
    );
    assert_eq!(
        lift(NodeOutcome::Transition {
            target: composite_target::<Latch>(held(), 1),
            kind: TransitionKind::External,
            handler_offset: 1,
            exits: latch_exits(),
        }),
        Ok(NodeOutcome::Transition {
            target: composite_target::<Frame>(right(), 3),
            kind: TransitionKind::External,
            handler_offset: 1,
            exits: right_exits(16),
        })
    );
    assert_eq!(
        lift(NodeOutcome::Terminate {
            exits: latch_exits(),
            handler_offset: Some(1),
        }),
        Ok(NodeOutcome::Terminate {
            exits: right_exits(16),
            handler_offset: Some(1),
        })
    );
    assert_eq!(
        lift(NodeOutcome::ExitPoint(
            LatchDone::Released,
            MountExits {
                own: None,
                inner: None
            }
        )),
        Err((
            LatchDone::Released,
            MountExits {
                own: None,
                inner: None
            }
        ))
    );
}

#[test]
fn lift_wraps_child_entries_as_inherited_entry() {
    let leaf = LatchState::Held(PinState::Idle);
    let entries = Some(RecordSum::Here(MountEntry {
        effect: Some(4u8),
        vertex: EntryVertex::Named(Vertex::Leaf),
        inner: (),
    }));
    let child_target = StateTarget::<Latch>::with_entries(leaf, Vertex::Leaf, entries);

    let lifted = NodeOutcome::Transition {
        target: child_target,
        kind: TransitionKind::Local,
        handler_offset: 0,
        exits: MountExits {
            own: None,
            inner: None,
        },
    }
    .lift::<Frame, FrameMountRight>();

    let expected = StateTarget::<Frame>::with_entries(
        FrameState::Right(LatchState::Held(PinState::Idle)),
        Vertex::Leaf,
        Some(RecordSum::There(RecordSum::Here(MountEntry {
            effect: None,
            vertex: EntryVertex::Inherit,
            inner: Some(RecordSum::Here(MountEntry {
                effect: Some(4u8),
                vertex: EntryVertex::Named(Vertex::Leaf),
                inner: (),
            })),
        }))),
    );

    assert_eq!(
        lifted,
        Ok(NodeOutcome::Transition {
            target: expected,
            kind: TransitionKind::Local,
            handler_offset: 0,
            exits: MountExits {
                own: None,
                inner: Some(RecordSum::There(RecordSum::Here(MountExits {
                    own: None,
                    inner: None,
                }))),
            },
        })
    );
}

#[test]
fn neutral_targets_and_entries() {
    assert_eq!(
        <FrameMountRight as MountOps<Frame>>::initial_target(),
        composite_target::<Frame>(FrameState::Right(LatchState::Held(PinState::Idle)), 2)
    );
    assert_eq!(
        <FrameMountRight as MountOps<Frame>>::initial_entries(&SubmachineNode::Mount),
        None
    );
}

#[test]
fn entry_point_target_carries_the_entry_effect() {
    let target = <FrameMountRight as MountOps<Frame>>::entry_point_target(LatchEntry::Resume);

    assert_eq!(
        target,
        entry_target::<Frame>(
            FrameState::Right(LatchState::Held(PinState::Idle)),
            2,
            Some(RecordSum::There(RecordSum::Here(MountEntry {
                effect: Some(7),
                vertex: EntryVertex::Named(Vertex::Composite { depth: 1 }),
                inner: None,
            })))
        )
    );
}
