use futures::executor::block_on;

use super::super::fixtures::{
    Latch, LatchState, LatchSuperstate, PinState, Rack, RackEvent, RackMountSlot, RackMountSpare,
    RackState, RackSuperstate,
};
use crate::private::AwaitableMountOps as _;
use crate::private::{
    Dispatched, EntryVertex, ExitProgress, MountEntry, MountExits, Mounts, NodeOutcome, RecordSum,
    TransitionKind, TransitionPhase, await_entry_effect, await_next_due_exit,
};
use crate::{Machine, StateTarget, SubmachineNode};

type RackMounts = <Rack as Machine>::Mounts;

fn held() -> LatchState {
    LatchState::Held(PinState::Idle)
}

fn rack_with_spare() -> Rack {
    Rack {
        spare: Some(Latch::default()),
        ..Rack::default()
    }
}

fn spare_trace(rack: &Rack) -> Option<&[&'static str]> {
    rack.spare.as_ref().map(Latch::recorded)
}

#[test]
fn awaitable_dispatch_crossings() {
    let mut vacant = Rack::default();
    let vacant_result = block_on(RackMountSpare::dispatch_state(
        &mut held(),
        &mut vacant,
        RackEvent::Ping,
        &mut (),
    ));

    assert_eq!(
        vacant_result,
        Dispatched {
            outcome: NodeOutcome::DeferToMount { mount_offset: 2 },
            event: RackEvent::Ping,
        }
    );

    let mut filled = rack_with_spare();
    let unprojected = block_on(RackMountSpare::dispatch_state(
        &mut held(),
        &mut filled,
        RackEvent::Other,
        &mut (),
    ));

    assert_eq!(
        unprojected,
        Dispatched {
            outcome: NodeOutcome::DeferToMount { mount_offset: 2 },
            event: RackEvent::Other,
        }
    );
    assert_eq!(spare_trace(&filled), Some(&[][..]));

    let dispatched = block_on(RackMountSpare::dispatch_state(
        &mut held(),
        &mut filled,
        RackEvent::Ping,
        &mut (),
    ));

    assert_eq!(
        dispatched,
        Dispatched {
            outcome: NodeOutcome::Transition {
                target: StateTarget::new(RackState::Slot(held())),
                kind: TransitionKind::External,
                handler_offset: 2,
                exits: MountExits {
                    own: Some(64),
                    inner: Some(RecordSum::There(RecordSum::Here(MountExits {
                        own: Some(16),
                        inner: None,
                    }))),
                },
            },
            event: RackEvent::Ping,
        }
    );
    assert_eq!(
        spare_trace(&filled),
        Some(
            &[
                "latch before dispatch",
                "latch dispatch",
                "latch after dispatch"
            ][..]
        )
    );
}

#[test]
fn awaitable_exit_point_super_defers() {
    let mut rack = Rack {
        slot: Some(Latch::default()),
        ..Rack::default()
    };
    let dispatched = block_on(RackMountSlot::dispatch_state(
        &mut held(),
        &mut rack,
        RackEvent::Ping,
        &mut (),
    ));

    assert_eq!(
        dispatched,
        Dispatched {
            outcome: NodeOutcome::DeferToMount { mount_offset: 2 },
            event: RackEvent::Ping,
        }
    );
}

#[test]
fn awaitable_superstate_dispatch_lifts_and_defers() {
    let mut superstate = LatchSuperstate::Held(SubmachineNode::Mount);
    let mut vacant = Rack::default();
    let deferred = block_on(RackMountSlot::dispatch_superstate(
        &mut superstate,
        &mut vacant,
        RackEvent::Ping,
        &mut (),
    ));

    // The superstate is one level deep inside the child.
    assert_eq!(
        deferred,
        Dispatched {
            outcome: NodeOutcome::DeferToMount { mount_offset: 1 },
            event: RackEvent::Ping,
        }
    );

    let mut rack = Rack {
        slot: Some(Latch::default()),
        ..Rack::default()
    };
    let dispatched = block_on(RackMountSlot::dispatch_superstate(
        &mut superstate,
        &mut rack,
        RackEvent::Ping,
        &mut (),
    ));

    assert_eq!(
        dispatched,
        Dispatched {
            outcome: NodeOutcome::Super,
            event: RackEvent::Ping,
        }
    );
    assert_eq!(
        rack.slot.as_ref().map(Latch::recorded),
        Some(&["latch before dispatch", "latch after dispatch"][..])
    );
}

#[test]
fn awaitable_addressing_projects() {
    let superstate = LatchSuperstate::Held(SubmachineNode::Mount);

    assert_eq!(
        RackMountSlot::state_is_addressed(&held(), RackEvent::Ping),
        (true, RackEvent::Ping)
    );
    assert_eq!(
        RackMountSlot::state_is_addressed(&held(), RackEvent::Other),
        (false, RackEvent::Other)
    );
    assert_eq!(
        RackMountSlot::superstate_is_addressed(&superstate, RackEvent::Ping),
        (true, RackEvent::Ping)
    );
    assert_eq!(
        RackMountSlot::superstate_is_addressed(&superstate, RackEvent::Other),
        (false, RackEvent::Other)
    );
}

#[test]
fn awaitable_mount_node_lifecycle() {
    let mut rack = Rack::default();
    let mut node = SubmachineNode::Mount;

    block_on(RackMountSlot::enter_superstate(
        &mut node,
        &mut rack,
        &mut (),
    ));

    assert!(rack.slot.is_some());

    block_on(RackMountSlot::enter_state(&mut held(), &mut rack, &mut ()));
    block_on(RackMountSlot::exit_state(&mut held(), &mut rack, &mut ()));

    assert_eq!(
        rack.slot.as_ref().map(Latch::recorded),
        Some(&["latch enter held", "latch exit held"][..])
    );

    block_on(RackMountSlot::exit_superstate(
        &mut node,
        &mut rack,
        &mut (),
    ));

    assert!(rack.slot.is_none());

    // Without an instance the actions are skipped.
    block_on(RackMountSlot::enter_state(&mut held(), &mut rack, &mut ()));

    assert!(rack.slot.is_none());

    block_on(RackMountSlot::enter_superstate(
        &mut node,
        &mut rack,
        &mut (),
    ));
    RackMountSlot::leave_silently(&mut node, &mut rack);

    assert!(rack.slot.is_none());
    assert!(rack.spare.is_none());
}

#[test]
fn awaitable_superstate_actions_run_on_the_instance() {
    let mut rack = Rack {
        slot: Some(Latch::default()),
        ..Rack::default()
    };
    let mut node = SubmachineNode::Inner(LatchSuperstate::Held(SubmachineNode::Mount));

    block_on(RackMountSlot::enter_superstate(
        &mut node,
        &mut rack,
        &mut (),
    ));
    block_on(RackMountSlot::exit_superstate(
        &mut node,
        &mut rack,
        &mut (),
    ));
    RackMountSlot::leave_silently(&mut node, &mut rack);

    // The mounted instance stays: only the mount node releases it.
    assert_eq!(
        rack.slot.as_ref().map(Latch::recorded),
        Some(
            &[
                "latch enter held superstate",
                "latch exit held superstate",
                "latch leave silently"
            ][..]
        )
    );
}

#[test]
fn awaitable_initial_effect_runs_for_the_mount_node_only() {
    let mut rack = Rack {
        slot: Some(Latch::default()),
        ..Rack::default()
    };
    let mut inner = SubmachineNode::Inner(LatchSuperstate::Held(SubmachineNode::Mount));

    block_on(RackMountSlot::run_initial_effect(
        &mut inner,
        &mut rack,
        &mut (),
    ));

    assert_eq!(rack.slot.as_ref().map(|latch| latch.effects), Some(0));

    block_on(RackMountSlot::run_initial_effect(
        &mut SubmachineNode::Mount,
        &mut rack,
        &mut (),
    ));

    assert_eq!(rack.slot.as_ref().map(|latch| latch.effects), Some(9));

    let mut vacant = Rack::default();

    block_on(RackMountSlot::run_initial_effect(
        &mut SubmachineNode::Mount,
        &mut vacant,
        &mut (),
    ));

    assert!(vacant.slot.is_none());
}

#[test]
fn awaitable_structure_and_hooks() {
    let mut state = held();

    assert_eq!(
        RackMountSlot::state_superstate(&mut state),
        Some(RackSuperstate::Slot(SubmachineNode::Inner(
            LatchSuperstate::Held(SubmachineNode::Mount)
        )))
    );
    assert_eq!(
        RackMountSlot::superstate_parent(LatchSuperstate::Held(SubmachineNode::Mount)),
        Some(RackSuperstate::Slot(SubmachineNode::Mount))
    );
    assert_eq!(
        RackMountSlot::superstate_parent(LatchSuperstate::Nested),
        Some(RackSuperstate::Slot(SubmachineNode::Inner(
            LatchSuperstate::Held(SubmachineNode::Mount)
        )))
    );

    assert_eq!(
        RackMountSlot::internal_transition_nesting(&mut held(), &mut held(), 1),
        1
    );
    assert_eq!(
        RackMountSlot::internal_transition_nesting(&mut held(), &mut held(), 3),
        0
    );

    let mut rack = Rack {
        slot: Some(Latch::default()),
        ..Rack::default()
    };

    // A transition that exits the mount node runs no hook of the child.
    block_on(RackMountSlot::internal_transition_hook(
        &mut held(),
        &mut held(),
        3,
        1,
        TransitionPhase::Before,
        &mut rack,
        &mut (),
    ));

    assert_eq!(rack.slot.as_ref().map(Latch::recorded), Some(&[][..]));

    for phase in [TransitionPhase::Before, TransitionPhase::After] {
        block_on(RackMountSlot::internal_transition_hook(
            &mut held(),
            &mut held(),
            1,
            1,
            phase,
            &mut rack,
            &mut (),
        ));
    }

    assert_eq!(
        rack.slot.as_ref().map(Latch::recorded),
        Some(&["latch before transition", "latch after transition"][..])
    );
}

#[test]
fn awaitable_structure_comparisons() {
    let mount: SubmachineNode<LatchSuperstate<'_>> = SubmachineNode::Mount;
    let inner = SubmachineNode::Inner(LatchSuperstate::Held(SubmachineNode::Mount));
    let inner_again = SubmachineNode::Inner(LatchSuperstate::Held(SubmachineNode::Mount));
    let nested = SubmachineNode::Inner(LatchSuperstate::Nested);

    assert!(RackMountSlot::same_state(&held(), &held()));
    assert!(RackMountSlot::same_superstate(
        &mount,
        &SubmachineNode::Mount
    ));
    assert!(!RackMountSlot::same_superstate(&mount, &inner));
    assert!(RackMountSlot::same_superstate(&inner, &inner_again));
    assert!(!RackMountSlot::same_superstate(&inner, &nested));
    assert_eq!(RackMountSlot::superstate_depth(&mount), 1);
    assert_eq!(RackMountSlot::superstate_depth(&inner), 2);
    assert_eq!(RackMountSlot::superstate_depth(&nested), 3);
}

#[test]
fn awaitable_next_due_exit_runs_child_first() {
    let mut rack = rack_with_spare();
    let mut exits: <RackMounts as Mounts<Rack>>::Exits = MountExits {
        own: Some(32),
        inner: Some(RecordSum::There(RecordSum::Here(MountExits {
            own: Some(16),
            inner: None,
        }))),
    };

    block_on(await_next_due_exit::<Rack>(
        &mut rack,
        &mut exits,
        ExitProgress {
            active_depth: 1,
            boundary_depth: 0,
            outermost: true,
        },
        &mut (),
    ));

    assert_eq!(rack.spare.as_ref().map(|latch| latch.effects), Some(16));
    assert_eq!(rack.effects, 0);
    assert_eq!(
        exits,
        MountExits {
            own: Some(32),
            inner: None,
        }
    );

    block_on(await_next_due_exit::<Rack>(
        &mut rack,
        &mut exits,
        ExitProgress {
            active_depth: 0,
            boundary_depth: 0,
            outermost: true,
        },
        &mut (),
    ));

    assert_eq!(rack.effects, 32);
    assert_eq!(
        exits,
        MountExits {
            own: None,
            inner: None,
        }
    );
}

#[test]
fn awaitable_entry_effect_runs_at_mount_level() {
    let entry = |effect| {
        Some(RecordSum::There(RecordSum::Here(MountEntry {
            effect,
            vertex: EntryVertex::Inherit,
            inner: None,
        })))
    };
    let mut rack = rack_with_spare();
    let mut entries: <RackMounts as Mounts<Rack>>::Entries = entry(Some(5));

    // The effect of the mount node waits for the level of the mount node.
    block_on(await_entry_effect::<Rack>(
        &mut rack,
        &mut entries,
        2,
        &mut (),
    ));

    assert_eq!(rack.spare.as_ref().map(|latch| latch.effects), Some(0));
    assert_eq!(entries, entry(Some(5)));

    block_on(await_entry_effect::<Rack>(
        &mut rack,
        &mut entries,
        1,
        &mut (),
    ));

    assert_eq!(rack.spare.as_ref().map(|latch| latch.effects), Some(5));
    assert_eq!(entries, entry(None));
}
