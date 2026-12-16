use core::convert::Infallible;

use futures::FutureExt;
use futures::executor::block_on;

use super::super::{Awaitable, Blocking, Submachine, TransitionKind};
use super::super::{AwaitableSubmachine, BlockingSubmachine, Dispatched, NodeOutcome};
use crate::{Machine, Outcome, StateTarget, Target};

// MARK: Lamp

#[derive(Default)]
struct Lamp {
    entered: u8,
    exited: u8,
}

#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
enum LampEvent {
    Toggle,
}

#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
enum LampState {
    On,
    Off,
}

#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
enum LampSuperstate {
    Powered,
}

impl Machine for Lamp {
    type State = LampState;
    type Event = LampEvent;
    type Context<'ctx, 'data: 'ctx> = ();
    type ExitPoint = Infallible;
    type Effect = ();
    type Mounts = ();

    fn initial() -> StateTarget<Self> {
        StateTarget::new(LampState::Off)
    }
}

impl crate::blocking::IntoStateMachine for Lamp {
    type Superstate<'sub> = LampSuperstate;
}

impl crate::blocking::State<Lamp> for LampState {
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Lamp,
        event: &LampEvent,
        _context: &mut (),
    ) -> Outcome<Lamp> {
        match (self, event) {
            (LampState::On, LampEvent::Toggle) => Outcome::Super,
            (LampState::Off, LampEvent::Toggle) => {
                Outcome::Transition(Target::State(StateTarget::new(LampState::On)), ())
            }
        }
    }

    fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Lamp,
        _context: &mut (),
    ) {
        shared_storage.entered += 1;
    }

    fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Lamp,
        _context: &mut (),
    ) {
        shared_storage.exited += 1;
    }

    fn superstate(&mut self) -> Option<LampSuperstate> {
        match self {
            LampState::On => Some(LampSuperstate::Powered),
            LampState::Off => None,
        }
    }
}

impl crate::blocking::Superstate<Lamp> for LampSuperstate {
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Lamp,
        _event: &LampEvent,
        _context: &mut (),
    ) -> Outcome<Lamp> {
        Outcome::Transition(Target::State(StateTarget::new(LampState::Off)), ())
    }

    fn same_state(&self, _other: &LampSuperstate) -> bool {
        true
    }

    fn __depth(&self) -> usize {
        1
    }
}

impl Submachine for Lamp {
    type Mode = Blocking;
    type EntryPoint = Infallible;

    fn __enter(entry_point: Infallible) -> (StateTarget<Self>, ()) {
        match entry_point {}
    }

    fn __superstate_initial_entries<'sub>(_superstate: &LampSuperstate)
    where
        Self: 'sub,
    {
    }
}

impl BlockingSubmachine for Lamp {}

// MARK: Fan

struct Fan;

#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
enum FanEvent {
    Spin,
}

#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
enum FanState {
    Fast,
    Idle,
}

#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
enum FanSuperstate {
    Spinning,
    Housing,
}

impl Machine for Fan {
    type State = FanState;
    type Event = FanEvent;
    type Context<'ctx, 'data: 'ctx> = ();
    type ExitPoint = Infallible;
    type Effect = ();
    type Mounts = ();

    fn initial() -> StateTarget<Self> {
        StateTarget::new(FanState::Idle)
    }
}

impl crate::awaitable::IntoStateMachine for Fan {
    type Superstate<'sub> = FanSuperstate;
}

impl crate::awaitable::State<Fan> for FanState {
    async fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Fan,
        event: &FanEvent,
        _context: &mut (),
    ) -> Outcome<Fan> {
        match (self, event) {
            (FanState::Fast, FanEvent::Spin) => Outcome::Super,
            (FanState::Idle, FanEvent::Spin) => Outcome::Handled,
        }
    }

    fn superstate(&mut self) -> Option<FanSuperstate> {
        match self {
            FanState::Fast => Some(FanSuperstate::Spinning),
            FanState::Idle => None,
        }
    }
}

impl crate::awaitable::Superstate<Fan> for FanSuperstate {
    async fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Fan,
        _event: &FanEvent,
        _context: &mut (),
    ) -> Outcome<Fan> {
        match self {
            FanSuperstate::Spinning => {
                Outcome::Transition(Target::State(StateTarget::new(FanState::Idle)), ())
            }
            FanSuperstate::Housing => Outcome::Super,
        }
    }

    fn superstate(self) -> Option<Self> {
        match self {
            FanSuperstate::Spinning => Some(FanSuperstate::Housing),
            FanSuperstate::Housing => None,
        }
    }

    fn same_state(&self, other: &FanSuperstate) -> bool {
        self == other
    }

    fn __depth(&self) -> usize {
        match self {
            FanSuperstate::Spinning => 2,
            FanSuperstate::Housing => 1,
        }
    }
}

impl Submachine for Fan {
    type Mode = Awaitable;
    type EntryPoint = Infallible;

    fn __enter(entry_point: Infallible) -> (StateTarget<Self>, ()) {
        match entry_point {}
    }

    fn __superstate_initial_entries<'sub>(_superstate: &FanSuperstate)
    where
        Self: 'sub,
    {
    }
}

// MARK: Tests

#[test]
fn blocking_leaf_dispatch_is_ready() {
    let dispatched = <Lamp as AwaitableSubmachine>::dispatch_state(
        &mut LampState::On,
        &mut Lamp::default(),
        LampEvent::Toggle,
        &mut (),
    )
    .now_or_never();

    assert_eq!(
        dispatched,
        Some(Dispatched {
            outcome: NodeOutcome::Super,
            event: LampEvent::Toggle,
        })
    );
}

#[test]
fn blocking_superstate_chain() {
    assert_eq!(
        <Lamp as AwaitableSubmachine>::state_superstate(&mut LampState::On),
        Some(LampSuperstate::Powered)
    );
    assert_eq!(
        <Lamp as AwaitableSubmachine>::superstate_depth(&LampSuperstate::Powered),
        1
    );
    assert_eq!(
        <Lamp as AwaitableSubmachine>::superstate_parent(LampSuperstate::Powered),
        None
    );
    assert_eq!(
        <Lamp as AwaitableSubmachine>::state_depth(&mut LampState::On),
        2
    );
    assert_eq!(
        <Lamp as AwaitableSubmachine>::state_depth(&mut LampState::Off),
        1
    );
}

#[test]
fn blocking_superstate_dispatch() {
    let mut lamp = Lamp::default();

    let dispatched = <Lamp as AwaitableSubmachine>::dispatch_superstate(
        &mut LampSuperstate::Powered,
        &mut lamp,
        LampEvent::Toggle,
        &mut (),
    )
    .now_or_never();

    assert_eq!(
        dispatched,
        Some(Dispatched {
            outcome: NodeOutcome::Transition {
                target: StateTarget::new(LampState::Off),
                kind: TransitionKind::External,
                handler_offset: 0,
                exits: Some(()),
            },
            event: LampEvent::Toggle,
        })
    );
}

#[test]
fn blocking_actions_run() {
    let mut lamp = Lamp::default();

    let entered =
        <Lamp as AwaitableSubmachine>::enter_state(&mut LampState::On, &mut lamp, &mut ())
            .now_or_never();
    let exited = <Lamp as AwaitableSubmachine>::exit_state(&mut LampState::On, &mut lamp, &mut ())
        .now_or_never();

    assert_eq!(entered, Some(()));
    assert_eq!(exited, Some(()));
    assert_eq!(lamp.entered, 1);
    assert_eq!(lamp.exited, 1);
}

#[test]
fn awaitable_superstate_chain() {
    let mut fan = Fan;

    let dispatched = block_on(<Fan as AwaitableSubmachine>::dispatch_state(
        &mut FanState::Fast,
        &mut fan,
        FanEvent::Spin,
        &mut (),
    ));

    assert_eq!(
        dispatched,
        Dispatched {
            outcome: NodeOutcome::Super,
            event: FanEvent::Spin,
        }
    );
    assert_eq!(
        <Fan as AwaitableSubmachine>::state_superstate(&mut FanState::Fast),
        Some(FanSuperstate::Spinning)
    );
    assert_eq!(
        <Fan as AwaitableSubmachine>::superstate_depth(&FanSuperstate::Spinning),
        2
    );
    assert_eq!(
        <Fan as AwaitableSubmachine>::superstate_parent(FanSuperstate::Spinning),
        Some(FanSuperstate::Housing)
    );
    assert_eq!(
        <Fan as AwaitableSubmachine>::superstate_parent(FanSuperstate::Housing),
        None
    );

    let lifted = block_on(<Fan as AwaitableSubmachine>::dispatch_superstate(
        &mut FanSuperstate::Spinning,
        &mut fan,
        FanEvent::Spin,
        &mut (),
    ));

    assert_eq!(
        lifted,
        Dispatched {
            outcome: NodeOutcome::Transition {
                target: StateTarget::new(FanState::Idle),
                kind: TransitionKind::External,
                handler_offset: 0,
                exits: Some(()),
            },
            event: FanEvent::Spin,
        }
    );
}
