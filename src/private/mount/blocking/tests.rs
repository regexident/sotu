use super::super::fixtures::{
    Frame, FrameEvent, FrameMountLeft, FrameMountRight, FrameState, FrameSuperstate, Latch,
    LatchState, LatchSuperstate, PinState,
};
use crate::private::BlockingMountOps as _;
use crate::private::{
    BlockingMountList, Dispatched, EntryVertex, ExitProgress, InnerExitStep, MountEntry,
    MountExits, MountList, Mounts, NodeOutcome, RecordSum, TransitionKind, TransitionPhase,
    run_entry_effect, run_next_due_exit,
};
use crate::{Machine, StateTarget, SubmachineNode};

type FrameMounts = <Frame as Machine>::Mounts;

fn held() -> LatchState {
    LatchState::Held(PinState::Idle)
}

fn frame_with_right() -> Frame {
    Frame {
        right: Some(Latch::default()),
        ..Frame::default()
    }
}

fn right_trace(frame: &Frame) -> Option<&[&'static str]> {
    frame.right.as_ref().map(Latch::recorded)
}

#[test]
fn state_addressing_projects() {
    assert_eq!(
        FrameMountRight::state_is_addressed(&held(), FrameEvent::Ping),
        (true, FrameEvent::Ping)
    );
    assert_eq!(
        FrameMountRight::state_is_addressed(&held(), FrameEvent::Other),
        (false, FrameEvent::Other)
    );
}

#[test]
fn superstate_addressing_projects() {
    let superstate = LatchSuperstate::Held(SubmachineNode::Mount);

    assert_eq!(
        FrameMountRight::superstate_is_addressed(&superstate, FrameEvent::Ping),
        (true, FrameEvent::Ping)
    );
    assert_eq!(
        FrameMountRight::superstate_is_addressed(&superstate, FrameEvent::Other),
        (false, FrameEvent::Other)
    );
}

#[test]
fn dispatch_defers_without_instance_or_projection() {
    let mut vacant = Frame::default();
    let vacant_result =
        FrameMountRight::dispatch_state(&mut held(), &mut vacant, FrameEvent::Ping, &mut ());

    assert_eq!(
        vacant_result,
        Dispatched {
            outcome: NodeOutcome::DeferToMount { mount_offset: 2 },
            event: FrameEvent::Ping,
        }
    );

    // The offset is the depth of the state inside the child, which is not
    // the depth of the mount node.
    let left_result =
        FrameMountLeft::dispatch_state(&mut held(), &mut vacant, FrameEvent::Ping, &mut ());

    assert_eq!(
        left_result,
        Dispatched {
            outcome: NodeOutcome::DeferToMount { mount_offset: 2 },
            event: FrameEvent::Ping,
        }
    );

    let mut filled = frame_with_right();
    let unprojected =
        FrameMountRight::dispatch_state(&mut held(), &mut filled, FrameEvent::Other, &mut ());

    assert_eq!(
        unprojected,
        Dispatched {
            outcome: NodeOutcome::DeferToMount { mount_offset: 2 },
            event: FrameEvent::Other,
        }
    );
    assert_eq!(right_trace(&filled), Some(&[][..]));
}

#[test]
fn exit_point_answer_wraps_child_exits() {
    let mut frame = frame_with_right();
    let dispatched =
        FrameMountRight::dispatch_state(&mut held(), &mut frame, FrameEvent::Ping, &mut ());

    assert_eq!(
        dispatched,
        Dispatched {
            outcome: NodeOutcome::Transition {
                target: StateTarget::new(FrameState::Left(held())),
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
            event: FrameEvent::Ping,
        }
    );
    assert_eq!(
        right_trace(&frame),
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
fn exit_point_super_defers() {
    let mut frame = Frame {
        left: Some(Latch::default()),
        ..Frame::default()
    };
    let dispatched =
        FrameMountLeft::dispatch_state(&mut held(), &mut frame, FrameEvent::Ping, &mut ());

    assert_eq!(
        dispatched,
        Dispatched {
            outcome: NodeOutcome::DeferToMount { mount_offset: 2 },
            event: FrameEvent::Ping,
        }
    );
}

#[test]
fn superstate_dispatch_lifts_and_defers() {
    let mut superstate = LatchSuperstate::Held(SubmachineNode::Mount);
    let mut vacant = Frame::default();
    let deferred = FrameMountRight::dispatch_superstate(
        &mut superstate,
        &mut vacant,
        FrameEvent::Ping,
        &mut (),
    );

    // The superstate is one level deep inside the child.
    assert_eq!(
        deferred,
        Dispatched {
            outcome: NodeOutcome::DeferToMount { mount_offset: 1 },
            event: FrameEvent::Ping,
        }
    );

    let mut frame = frame_with_right();
    let dispatched = FrameMountRight::dispatch_superstate(
        &mut superstate,
        &mut frame,
        FrameEvent::Ping,
        &mut (),
    );

    assert_eq!(
        dispatched,
        Dispatched {
            outcome: NodeOutcome::Super,
            event: FrameEvent::Ping,
        }
    );
    assert_eq!(
        right_trace(&frame),
        Some(&["latch before dispatch", "latch after dispatch"][..])
    );
}

#[test]
fn state_actions_run_on_the_instance() {
    let mut frame = frame_with_right();

    FrameMountRight::enter_state(&mut held(), &mut frame, &mut ());
    FrameMountRight::exit_state(&mut held(), &mut frame, &mut ());

    assert_eq!(
        right_trace(&frame),
        Some(&["latch enter held", "latch exit held"][..])
    );

    // Without an instance the actions are skipped.
    let mut vacant = Frame::default();

    FrameMountRight::enter_state(&mut held(), &mut vacant, &mut ());
    FrameMountRight::exit_state(&mut held(), &mut vacant, &mut ());

    assert_eq!(right_trace(&vacant), None);
}

#[test]
fn mount_node_installs_and_releases() {
    let mut frame = Frame::default();
    let mut node = SubmachineNode::Mount;

    FrameMountRight::enter_superstate(&mut node, &mut frame, &mut ());

    assert!(frame.right.is_some());

    FrameMountRight::exit_superstate(&mut node, &mut frame, &mut ());

    assert!(frame.right.is_none());

    FrameMountRight::enter_superstate(&mut node, &mut frame, &mut ());
    FrameMountRight::leave_silently(&mut node, &mut frame);

    assert!(frame.right.is_none());
    assert!(frame.left.is_none());
}

#[test]
fn mount_node_entry_keeps_an_existing_instance() {
    let mut frame = Frame {
        right: Some(Latch {
            effects: 3,
            ..Latch::default()
        }),
        ..Frame::default()
    };

    FrameMountRight::enter_superstate(&mut SubmachineNode::Mount, &mut frame, &mut ());

    assert_eq!(frame.right.as_ref().map(|latch| latch.effects), Some(3));
}

#[test]
fn superstate_actions_run_on_the_instance() {
    let mut frame = frame_with_right();
    let mut node = SubmachineNode::Inner(LatchSuperstate::Held(SubmachineNode::Mount));

    FrameMountRight::enter_superstate(&mut node, &mut frame, &mut ());
    FrameMountRight::exit_superstate(&mut node, &mut frame, &mut ());

    // The mounted instance stays: only the mount node releases it.
    assert_eq!(
        right_trace(&frame),
        Some(&["latch enter held superstate", "latch exit held superstate"][..])
    );

    // Without an instance the actions are skipped.
    let mut vacant = Frame::default();

    FrameMountRight::enter_superstate(&mut node, &mut vacant, &mut ());
    FrameMountRight::exit_superstate(&mut node, &mut vacant, &mut ());

    assert_eq!(right_trace(&vacant), None);
}

#[test]
fn leaving_a_superstate_silently_reaches_the_instance() {
    let mut frame = frame_with_right();
    let mut node = SubmachineNode::Inner(LatchSuperstate::Held(SubmachineNode::Mount));

    FrameMountRight::leave_silently(&mut node, &mut frame);

    assert_eq!(right_trace(&frame), Some(&["latch leave silently"][..]));

    let mut vacant = Frame::default();

    FrameMountRight::leave_silently(&mut node, &mut vacant);

    assert_eq!(right_trace(&vacant), None);
}

#[test]
fn superstate_structure() {
    let mut state = held();

    assert_eq!(
        FrameMountRight::state_superstate(&mut state),
        Some(FrameSuperstate::Right(SubmachineNode::Inner(
            LatchSuperstate::Held(SubmachineNode::Mount)
        )))
    );

    let mount: SubmachineNode<LatchSuperstate<'_>> = SubmachineNode::Mount;
    let inner = SubmachineNode::Inner(LatchSuperstate::Held(SubmachineNode::Mount));

    assert!(FrameMountRight::same_superstate(
        &mount,
        &SubmachineNode::Mount
    ));
    assert!(!FrameMountRight::same_superstate(&mount, &inner));
    assert_eq!(FrameMountRight::superstate_depth(&mount), 2);

    // The child's own depth of `Held` is 1 and of `Nested` is 2.
    assert_eq!(FrameMountRight::superstate_depth(&inner), 3);
    assert_eq!(
        FrameMountRight::superstate_depth(&SubmachineNode::Inner(LatchSuperstate::Nested)),
        4
    );

    let inner_again = SubmachineNode::Inner(LatchSuperstate::Held(SubmachineNode::Mount));
    let nested = SubmachineNode::Inner(LatchSuperstate::Nested);

    assert!(FrameMountRight::same_superstate(&inner, &inner_again));
    assert!(!FrameMountRight::same_superstate(&inner, &nested));
    assert!(!FrameMountRight::same_superstate(&inner, &mount));
}

#[test]
fn superstate_parents_end_at_the_mount_node() {
    let mut superstate = LatchSuperstate::Held(SubmachineNode::Mount);

    assert_eq!(
        FrameMountRight::superstate_parent(&mut superstate),
        Some(FrameSuperstate::Right(SubmachineNode::Mount))
    );
    assert_eq!(
        FrameMountRight::superstate_into_parent(superstate),
        Some(FrameSuperstate::Right(SubmachineNode::Mount))
    );
}

#[test]
fn nested_superstate_parents_stay_inside_the_child() {
    let mut nested = LatchSuperstate::Nested;

    assert_eq!(
        FrameMountRight::superstate_parent(&mut nested),
        Some(FrameSuperstate::Right(SubmachineNode::Inner(
            LatchSuperstate::Held(SubmachineNode::Mount)
        )))
    );
    assert_eq!(
        FrameMountRight::superstate_into_parent(nested),
        Some(FrameSuperstate::Right(SubmachineNode::Inner(
            LatchSuperstate::Held(SubmachineNode::Mount)
        )))
    );
}

#[test]
fn initial_effect_runs_for_the_mount_node_only() {
    let mut frame = frame_with_right();
    let mut inner = SubmachineNode::Inner(LatchSuperstate::Held(SubmachineNode::Mount));

    FrameMountRight::run_initial_effect(&mut inner, &mut frame, &mut ());

    assert_eq!(frame.right.as_ref().map(|latch| latch.effects), Some(0));

    FrameMountRight::run_initial_effect(&mut SubmachineNode::Mount, &mut frame, &mut ());

    assert_eq!(frame.right.as_ref().map(|latch| latch.effects), Some(9));

    let mut vacant = Frame::default();

    FrameMountRight::run_initial_effect(&mut SubmachineNode::Mount, &mut vacant, &mut ());

    assert!(vacant.right.is_none());
}

#[test]
fn inner_exit_step_follows_the_child_record() {
    type Inner = <FrameMounts as MountList<Frame>>::InnerExits;

    let run = |frame: &mut Frame, inner: &mut Inner, active_depth| {
        <FrameMounts as BlockingMountList<Frame>>::run_next_due_inner_exit(
            frame,
            inner,
            ExitProgress {
                active_depth,
                boundary_depth: 0,
                outermost: false,
            },
            &mut (),
        )
    };
    let right =
        |own, inner| -> Inner { RecordSum::There(RecordSum::Here(MountExits { own, inner })) };

    // Nothing is due while the mount node is not active.
    let mut frame = frame_with_right();
    let mut inner = right(Some(16), None);

    assert_eq!(run(&mut frame, &mut inner, 1), InnerExitStep::NotDue);
    assert_eq!(frame.right.as_ref().map(|latch| latch.effects), Some(0));
    assert_eq!(inner, right(Some(16), None));

    // The effect of the child runs, and its record holds nothing more.
    assert_eq!(run(&mut frame, &mut inner, 2), InnerExitStep::Spent);
    assert_eq!(frame.right.as_ref().map(|latch| latch.effects), Some(16));
    assert_eq!(inner, right(None, None));

    // The record of the grandchild still holds an effect.
    let mut frame = frame_with_right();
    let mut inner = right(Some(16), Some(RecordSum::Here(Some(8))));

    assert_eq!(run(&mut frame, &mut inner, 2), InnerExitStep::Ran);
    assert_eq!(frame.right.as_ref().map(|latch| latch.effects), Some(16));
    assert_eq!(inner, right(None, Some(RecordSum::Here(Some(8)))));

    // Without an instance the record is dropped without running anything.
    let mut vacant = Frame::default();
    let mut inner = right(Some(16), None);

    assert_eq!(run(&mut vacant, &mut inner, 2), InnerExitStep::Spent);
    assert!(vacant.right.is_none());
}

#[test]
fn next_due_exit_runs_child_then_own() {
    let mut frame = frame_with_right();
    let mut exits: <FrameMounts as Mounts<Frame>>::Exits = MountExits {
        own: Some(32),
        inner: Some(RecordSum::There(RecordSum::Here(MountExits {
            own: Some(16),
            inner: None,
        }))),
    };

    run_next_due_exit::<Frame>(
        &mut frame,
        &mut exits,
        ExitProgress {
            active_depth: 2,
            boundary_depth: 0,
            outermost: true,
        },
        &mut (),
    );

    assert_eq!(frame.right.as_ref().map(|latch| latch.effects), Some(16));
    assert_eq!(frame.effects, 0);
    assert_eq!(
        exits,
        MountExits {
            own: Some(32),
            inner: None,
        }
    );

    run_next_due_exit::<Frame>(
        &mut frame,
        &mut exits,
        ExitProgress {
            active_depth: 0,
            boundary_depth: 0,
            outermost: true,
        },
        &mut (),
    );

    assert_eq!(frame.effects, 32);
    assert_eq!(
        exits,
        MountExits {
            own: None,
            inner: None,
        }
    );
}

#[test]
fn next_due_exit_prefers_the_child_when_both_are_due() {
    let mut frame = frame_with_right();
    let mut exits: <FrameMounts as Mounts<Frame>>::Exits = MountExits {
        own: Some(32),
        inner: Some(RecordSum::There(RecordSum::Here(MountExits {
            own: Some(16),
            inner: None,
        }))),
    };
    let progress = ExitProgress {
        active_depth: 2,
        boundary_depth: 2,
        outermost: true,
    };

    // The effect of the mount node is outermost and due, and the effect of
    // the child is due too: the child runs first.
    run_next_due_exit::<Frame>(&mut frame, &mut exits, progress, &mut ());

    assert_eq!(frame.right.as_ref().map(|latch| latch.effects), Some(16));
    assert_eq!(frame.effects, 0);

    run_next_due_exit::<Frame>(&mut frame, &mut exits, progress, &mut ());

    assert_eq!(frame.effects, 32);
}

#[test]
fn entry_effect_runs_at_mount_level() {
    let entry = |effect| {
        Some(RecordSum::There(RecordSum::Here(MountEntry {
            effect,
            vertex: EntryVertex::Inherit,
            inner: None,
        })))
    };
    let mut frame = frame_with_right();
    let mut entries: <FrameMounts as Mounts<Frame>>::Entries = entry(Some(5));

    // The effect of the mount node waits for the level of the mount node.
    run_entry_effect::<Frame>(&mut frame, &mut entries, 1, &mut ());
    run_entry_effect::<Frame>(&mut frame, &mut entries, 3, &mut ());

    assert_eq!(frame.right.as_ref().map(|latch| latch.effects), Some(0));
    assert_eq!(entries, entry(Some(5)));

    run_entry_effect::<Frame>(&mut frame, &mut entries, 2, &mut ());

    assert_eq!(frame.right.as_ref().map(|latch| latch.effects), Some(5));
    assert_eq!(entries, entry(None));
}

#[test]
fn internal_transition_hook_runs_child_hooks() {
    assert_eq!(
        FrameMountRight::internal_transition_nesting(&mut held(), &mut held(), 1),
        1
    );
    assert_eq!(
        FrameMountRight::internal_transition_nesting(&mut held(), &mut held(), 3),
        0
    );

    let mut frame = frame_with_right();
    let hook = |frame: &mut Frame, exit_levels, phase| {
        FrameMountRight::internal_transition_hook(
            &mut held(),
            &mut held(),
            exit_levels,
            1,
            phase,
            frame,
            &mut (),
        );
    };

    // A transition that exits the mount node runs no hook of the child.
    hook(&mut frame, 3, TransitionPhase::Before);

    assert_eq!(right_trace(&frame), Some(&[][..]));

    hook(&mut frame, 1, TransitionPhase::Before);
    hook(&mut frame, 1, TransitionPhase::After);

    assert_eq!(
        right_trace(&frame),
        Some(&["latch before transition", "latch after transition"][..])
    );
}
