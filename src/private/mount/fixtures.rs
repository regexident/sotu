//! Hand-written machines that the tests of mounts run against.
//!
//! `Pin` mounts nothing, `Latch` mounts `Pin` once and `Frame` mounts `Latch`
//! twice, so the tests see records that nest three levels deep and a mount
//! list with more than one entry. All three are blocking. With the `async`
//! feature, `Rack` is an awaitable parent that mounts the blocking `Latch`
//! twice. These are test fixtures: they implement only the trait methods that
//! the tests need, and the tests use each of them only in part.

#![allow(dead_code)]

use core::convert::Infallible;

use crate::event::SubEvent;
use crate::private::{
    Blocking, BlockingMount, BlockingSubmachine, ContextOperation, ExitPointHandled,
    ExitPointHandler, ExitPointlessSubmachine, First, Mount, Mounts, Next, Submachine,
    SubmachineContext, SubmachineSuperstate, composite_target,
};
use crate::{Machine, Outcome, StateOrSuperstate, StateTarget, SubmachineNode, Target, blocking};

// MARK: Pin

/// The grandchild fixture, which mounts nothing.
#[derive(Default)]
pub struct Pin {
    pub effects: u8,
}

#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub enum PinEvent {
    Ping,
}

#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub enum PinState {
    Idle,
}

impl Machine for Pin {
    type State = PinState;
    type ExitPoint = Infallible;
    type Effect = u8;
    type Mounts = ();

    fn initial() -> StateTarget<Self> {
        StateTarget::new(PinState::Idle)
    }
}

impl blocking::IntoStateMachine for Pin {
    type Event = PinEvent;
    type Context<'ctx, 'data: 'ctx> = ();
    type Superstate<'sub> = ();

    fn call_effect<'ctx, 'data: 'ctx>(&mut self, effect: &u8, _context: &mut ()) {
        self.effects = self.effects.wrapping_add(*effect);
    }
}

impl blocking::State<Pin> for PinState {
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Pin,
        _event: &PinEvent,
        _context: &mut (),
    ) -> Outcome<Pin> {
        Outcome::Super
    }
}

impl Submachine for Pin {
    type Event = PinEvent;
    type Mode = Blocking;
    type EntryPoint = Infallible;

    fn __enter(entry_point: Infallible) -> (StateTarget<Self>, u8) {
        match entry_point {}
    }

    fn __superstate_initial_entries<'sub>(
        _superstate: &SubmachineSuperstate<'sub, Self>,
    ) -> <<Self as Machine>::Mounts as Mounts<Self>>::Entries
    where
        Self: 'sub,
    {
    }
}

impl BlockingSubmachine for Pin {}

impl ExitPointlessSubmachine for Pin {}

// MARK: Latch

/// The child fixture, which mounts `Pin` once at depth 1.
#[derive(Default)]
pub struct Latch {
    pub pin: Option<Pin>,
    pub effects: u16,
    pub trace: [&'static str; 8],
    pub traced: usize,
}

impl Latch {
    /// Append `entry` to the trace, dropping it once the trace is full.
    pub fn record(&mut self, entry: &'static str) {
        if let Some(slot) = self.trace.get_mut(self.traced) {
            *slot = entry;
            self.traced += 1;
        }
    }

    /// Return the entries that were recorded, in order.
    pub fn recorded(&self) -> &[&'static str] {
        &self.trace[..self.traced]
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub enum LatchEvent {
    Ping,
}

impl SubEvent<LatchEvent> for PinEvent {
    fn accepts(_parent: &LatchEvent) -> bool {
        true
    }

    fn project(parent: LatchEvent) -> Result<Self, LatchEvent> {
        match parent {
            LatchEvent::Ping => Ok(Self::Ping),
        }
    }

    fn embed(self) -> LatchEvent {
        match self {
            Self::Ping => LatchEvent::Ping,
        }
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub enum LatchState {
    Held(PinState),
}

#[derive(Eq, PartialEq, Debug)]
pub enum LatchSuperstate<'sub> {
    Held(SubmachineNode<SubmachineSuperstate<'sub, Pin>>),
    /// A superstate nested directly inside `Held`.
    Nested,
}

/// The exit point of `Latch`.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub enum LatchDone {
    Released,
}

/// The entry point through which a parent enters `Latch` at its mount node.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub enum LatchEntry {
    Resume,
}

impl Machine for Latch {
    type State = LatchState;
    type ExitPoint = LatchDone;
    type Effect = u16;
    type Mounts = (LatchMountHeld, ());

    fn initial() -> StateTarget<Self> {
        StateTarget::new(LatchState::Held(PinState::Idle))
    }

    fn initial_effect() -> Option<u16> {
        Some(9)
    }
}

impl blocking::IntoStateMachine for Latch {
    type Event = LatchEvent;
    type Context<'ctx, 'data: 'ctx> = ();
    type Superstate<'sub> = LatchSuperstate<'sub>;

    fn before_dispatch<'ctx, 'data: 'ctx>(
        &mut self,
        _node: StateOrSuperstate<'_, LatchState, LatchSuperstate<'_>>,
        _event: &LatchEvent,
        _context: &mut (),
    ) {
        self.record("latch before dispatch");
    }

    fn after_dispatch<'ctx, 'data: 'ctx>(
        &mut self,
        _node: StateOrSuperstate<'_, LatchState, LatchSuperstate<'_>>,
        _event: &LatchEvent,
        _context: &mut (),
    ) {
        self.record("latch after dispatch");
    }

    fn before_transition<'ctx, 'data: 'ctx>(
        &mut self,
        _source: &LatchState,
        _target: &LatchState,
        _context: &mut (),
    ) {
        self.record("latch before transition");
    }

    fn after_transition<'ctx, 'data: 'ctx>(
        &mut self,
        _source: &LatchState,
        _target: &LatchState,
        _context: &mut (),
    ) {
        self.record("latch after transition");
    }

    fn call_effect<'ctx, 'data: 'ctx>(&mut self, effect: &u16, _context: &mut ()) {
        self.record("latch effect");
        self.effects = self.effects.wrapping_add(*effect);
    }
}

/// The leaf of `Latch` leaves the machine through its exit point when pinged,
/// and sits inside the mount node of `Pin`.
impl blocking::State<Latch> for LatchState {
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Latch,
        event: &LatchEvent,
        _context: &mut (),
    ) -> Outcome<Latch> {
        shared_storage.record("latch dispatch");

        match event {
            LatchEvent::Ping => Outcome::Transition(Target::ExitPoint(LatchDone::Released), 16),
        }
    }

    fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Latch,
        _context: &mut (),
    ) {
        shared_storage.record("latch enter held");
    }

    fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Latch,
        _context: &mut (),
    ) {
        shared_storage.record("latch exit held");
    }

    fn superstate(&mut self) -> Option<LatchSuperstate<'_>> {
        Some(LatchSuperstate::Held(SubmachineNode::Mount))
    }
}

impl blocking::Superstate<Latch> for LatchSuperstate<'_> {
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Latch,
        _event: &LatchEvent,
        _context: &mut (),
    ) -> Outcome<Latch> {
        Outcome::Super
    }

    fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Latch,
        _context: &mut (),
    ) {
        shared_storage.record("latch enter held superstate");
    }

    fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Latch,
        _context: &mut (),
    ) {
        shared_storage.record("latch exit held superstate");
    }

    fn superstate(&mut self) -> Option<LatchSuperstate<'_>> {
        match self {
            LatchSuperstate::Held(_) => None,
            LatchSuperstate::Nested => Some(LatchSuperstate::Held(SubmachineNode::Mount)),
        }
    }

    fn same_state(&self, other: &LatchSuperstate<'_>) -> bool {
        match (self, other) {
            (LatchSuperstate::Held(node), LatchSuperstate::Held(other_node)) => node == other_node,
            (LatchSuperstate::Nested, LatchSuperstate::Nested) => true,
            _ => false,
        }
    }

    fn __depth(&self) -> usize {
        match self {
            LatchSuperstate::Held(_) => 1,
            LatchSuperstate::Nested => 2,
        }
    }

    fn __into_parent(self) -> Option<Self> {
        match self {
            LatchSuperstate::Held(_) => None,
            LatchSuperstate::Nested => Some(LatchSuperstate::Held(SubmachineNode::Mount)),
        }
    }

    fn __leave_silently(&mut self, shared_storage: &mut Latch) {
        shared_storage.record("latch leave silently");
    }
}

impl Submachine for Latch {
    type Event = LatchEvent;
    type Mode = Blocking;
    type EntryPoint = LatchEntry;

    fn __enter(entry_point: LatchEntry) -> (StateTarget<Self>, u16) {
        match entry_point {
            LatchEntry::Resume => (
                composite_target::<Self>(LatchState::Held(PinState::Idle), 1),
                7,
            ),
        }
    }

    fn __superstate_initial_entries<'sub>(
        _superstate: &SubmachineSuperstate<'sub, Self>,
    ) -> <<Self as Machine>::Mounts as Mounts<Self>>::Entries
    where
        Self: 'sub,
    {
        <<Self as Machine>::Mounts as Mounts<Self>>::no_entries()
    }
}

impl BlockingSubmachine for Latch {}

/// The mount of `Pin` in `Latch`.
pub struct LatchMountHeld;

impl Mount<Latch> for LatchMountHeld {
    type Child = Pin;
    const DEPTH: usize = 1;
    type Position = First;

    fn instance(storage: &mut Latch) -> Option<&mut Pin> {
        storage.pin.as_mut()
    }

    fn release(storage: &mut Latch) {
        storage.pin = None;
    }

    fn wrap_state(state: PinState) -> LatchState {
        LatchState::Held(state)
    }

    fn wrap_superstate<'sub>(
        node: SubmachineNode<SubmachineSuperstate<'sub, Pin>>,
    ) -> LatchSuperstate<'sub>
    where
        Latch: 'sub,
        Pin: 'sub,
    {
        LatchSuperstate::Held(node)
    }
}

// MARK: Frame

/// The parent fixture, which mounts `Latch` twice, at depth 1 and at depth 2.
#[derive(Default)]
pub struct Frame {
    pub left: Option<Latch>,
    pub right: Option<Latch>,
    pub effects: u32,
}

#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub enum FrameEvent {
    Ping,
    Other,
}

impl SubEvent<FrameEvent> for LatchEvent {
    fn accepts(parent: &FrameEvent) -> bool {
        matches!(parent, FrameEvent::Ping)
    }

    fn project(parent: FrameEvent) -> Result<Self, FrameEvent> {
        match parent {
            FrameEvent::Ping => Ok(Self::Ping),
            other @ FrameEvent::Other => Err(other),
        }
    }

    fn embed(self) -> FrameEvent {
        match self {
            Self::Ping => FrameEvent::Ping,
        }
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub enum FrameState {
    Left(LatchState),
    Right(LatchState),
}

/// The superstates of `Frame`. `Right` lies inside `Bay`.
#[derive(Eq, PartialEq, Debug)]
pub enum FrameSuperstate<'sub> {
    Bay,
    Left(SubmachineNode<SubmachineSuperstate<'sub, Latch>>),
    Right(SubmachineNode<SubmachineSuperstate<'sub, Latch>>),
}

impl Machine for Frame {
    type State = FrameState;
    type ExitPoint = Infallible;
    type Effect = u32;
    type Mounts = (FrameMountLeft, (FrameMountRight, ()));

    fn initial() -> StateTarget<Self> {
        StateTarget::new(FrameState::Left(LatchState::Held(PinState::Idle)))
    }
}

impl blocking::IntoStateMachine for Frame {
    type Event = FrameEvent;
    type Context<'ctx, 'data: 'ctx> = ();
    type Superstate<'sub> = FrameSuperstate<'sub>;

    fn call_effect<'ctx, 'data: 'ctx>(&mut self, effect: &u32, _context: &mut ()) {
        self.effects = self.effects.wrapping_add(*effect);
    }
}

impl blocking::State<Frame> for FrameState {
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Frame,
        _event: &FrameEvent,
        _context: &mut (),
    ) -> Outcome<Frame> {
        Outcome::Super
    }
}

impl blocking::Superstate<Frame> for FrameSuperstate<'_> {
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Frame,
        _event: &FrameEvent,
        _context: &mut (),
    ) -> Outcome<Frame> {
        Outcome::Super
    }

    fn same_state(&self, other: &FrameSuperstate<'_>) -> bool {
        matches!(
            (self, other),
            (FrameSuperstate::Bay, FrameSuperstate::Bay)
                | (FrameSuperstate::Left(_), FrameSuperstate::Left(_))
                | (FrameSuperstate::Right(_), FrameSuperstate::Right(_))
        )
    }
}

impl Submachine for Frame {
    type Event = FrameEvent;
    type Mode = Blocking;
    type EntryPoint = Infallible;

    fn __enter(entry_point: Infallible) -> (StateTarget<Self>, u32) {
        match entry_point {}
    }

    fn __superstate_initial_entries<'sub>(
        _superstate: &SubmachineSuperstate<'sub, Self>,
    ) -> <<Self as Machine>::Mounts as Mounts<Self>>::Entries
    where
        Self: 'sub,
    {
        <<Self as Machine>::Mounts as Mounts<Self>>::no_entries()
    }
}

impl BlockingSubmachine for Frame {}

/// The mount of the left `Latch` in `Frame`.
pub struct FrameMountLeft;

impl Mount<Frame> for FrameMountLeft {
    type Child = Latch;
    const DEPTH: usize = 1;
    type Position = First;

    fn instance(storage: &mut Frame) -> Option<&mut Latch> {
        storage.left.as_mut()
    }

    fn release(storage: &mut Frame) {
        storage.left = None;
    }

    fn wrap_state(state: LatchState) -> FrameState {
        FrameState::Left(state)
    }

    fn wrap_superstate<'sub>(
        node: SubmachineNode<SubmachineSuperstate<'sub, Latch>>,
    ) -> FrameSuperstate<'sub>
    where
        Frame: 'sub,
        Latch: 'sub,
    {
        FrameSuperstate::Left(node)
    }
}

/// The mount of the right `Latch` in `Frame`.
pub struct FrameMountRight;

impl Mount<Frame> for FrameMountRight {
    type Child = Latch;
    const DEPTH: usize = 2;
    type Position = Next<First>;

    fn instance(storage: &mut Frame) -> Option<&mut Latch> {
        storage.right.as_mut()
    }

    fn release(storage: &mut Frame) {
        storage.right = None;
    }

    fn wrap_state(state: LatchState) -> FrameState {
        FrameState::Right(state)
    }

    fn wrap_superstate<'sub>(
        node: SubmachineNode<SubmachineSuperstate<'sub, Latch>>,
    ) -> FrameSuperstate<'sub>
    where
        Frame: 'sub,
        Latch: 'sub,
    {
        FrameSuperstate::Right(node)
    }
}

impl BlockingMount<Frame> for FrameMountLeft {
    type ExitPoints = ExitPointHandled;

    fn install<'ctx, 'data: 'ctx>(
        storage: &mut Frame,
        _context: &mut SubmachineContext<'ctx, 'data, Frame>,
    ) {
        if storage.left.is_none() {
            storage.left = Some(Latch::default());
        }
    }

    fn with_context<'ctx, 'data: 'ctx, O: ContextOperation<Latch>>(
        context: &mut SubmachineContext<'ctx, 'data, Frame>,
        operation: O,
    ) -> O::Output {
        operation.run(context)
    }
}

/// The left mount declines every exit of its `Latch`.
impl ExitPointHandler<Frame> for FrameMountLeft {
    fn call_exit_point_handler<'ctx, 'data: 'ctx>(
        _storage: &mut Frame,
        exit_point: LatchDone,
        _context: &mut SubmachineContext<'ctx, 'data, Frame>,
    ) -> Outcome<Frame> {
        match exit_point {
            LatchDone::Released => Outcome::Super,
        }
    }
}

impl BlockingMount<Frame> for FrameMountRight {
    type ExitPoints = ExitPointHandled;

    fn install<'ctx, 'data: 'ctx>(
        storage: &mut Frame,
        _context: &mut SubmachineContext<'ctx, 'data, Frame>,
    ) {
        if storage.right.is_none() {
            storage.right = Some(Latch::default());
        }
    }

    fn with_context<'ctx, 'data: 'ctx, O: ContextOperation<Latch>>(
        context: &mut SubmachineContext<'ctx, 'data, Frame>,
        operation: O,
    ) -> O::Output {
        operation.run(context)
    }
}

/// The right mount answers every exit of its `Latch` with a transition to the
/// left `Latch` and an effect of 64.
impl ExitPointHandler<Frame> for FrameMountRight {
    fn call_exit_point_handler<'ctx, 'data: 'ctx>(
        _storage: &mut Frame,
        exit_point: LatchDone,
        _context: &mut SubmachineContext<'ctx, 'data, Frame>,
    ) -> Outcome<Frame> {
        match exit_point {
            LatchDone::Released => Outcome::Transition(
                Target::State(StateTarget::new(FrameState::Left(LatchState::Held(
                    PinState::Idle,
                )))),
                64,
            ),
        }
    }
}

// MARK: Rack

#[cfg(feature = "async")]
pub use rack::*;

/// The awaitable parent fixture, which mounts the blocking `Latch` twice.
#[cfg(feature = "async")]
mod rack {
    use core::convert::Infallible;

    use super::{Latch, LatchDone, LatchEvent, LatchState, PinState};
    use crate::event::SubEvent;
    use crate::private::{
        AsyncContextOperation, Awaitable, AwaitableExitPointHandler, AwaitableMount,
        ExitPointHandled, First, Mount, Mounts, Next, Submachine, SubmachineContext,
        SubmachineSuperstate,
    };
    use crate::{Machine, Outcome, StateTarget, SubmachineNode, Target, awaitable};

    /// The parent fixture, which mounts `Latch` twice, both at depth 1.
    #[derive(Default)]
    pub struct Rack {
        pub slot: Option<Latch>,
        pub spare: Option<Latch>,
        pub effects: u32,
    }

    #[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
    pub enum RackEvent {
        Ping,
        Other,
    }

    impl SubEvent<RackEvent> for LatchEvent {
        fn accepts(parent: &RackEvent) -> bool {
            matches!(parent, RackEvent::Ping)
        }

        fn project(parent: RackEvent) -> Result<Self, RackEvent> {
            match parent {
                RackEvent::Ping => Ok(Self::Ping),
                other @ RackEvent::Other => Err(other),
            }
        }

        fn embed(self) -> RackEvent {
            match self {
                Self::Ping => RackEvent::Ping,
            }
        }
    }

    #[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
    pub enum RackState {
        Slot(LatchState),
        Spare(LatchState),
    }

    #[derive(Eq, PartialEq, Debug)]
    pub enum RackSuperstate<'sub> {
        Slot(SubmachineNode<SubmachineSuperstate<'sub, Latch>>),
        Spare(SubmachineNode<SubmachineSuperstate<'sub, Latch>>),
    }

    impl Machine for Rack {
        type State = RackState;
        type ExitPoint = Infallible;
        type Effect = u32;
        type Mounts = (RackMountSlot, (RackMountSpare, ()));

        fn initial() -> StateTarget<Self> {
            StateTarget::new(RackState::Slot(LatchState::Held(PinState::Idle)))
        }
    }

    impl awaitable::IntoStateMachine for Rack {
        type Event = RackEvent;
        type Context<'ctx, 'data: 'ctx> = ();
        type Superstate<'sub> = RackSuperstate<'sub>;

        async fn call_effect<'ctx, 'data: 'ctx>(&mut self, effect: &u32, _context: &mut ()) {
            self.effects = self.effects.wrapping_add(*effect);
        }
    }

    impl awaitable::State<Rack> for RackState {
        async fn call_handler<'ctx, 'data: 'ctx>(
            &mut self,
            _shared_storage: &mut Rack,
            _event: &RackEvent,
            _context: &mut (),
        ) -> Outcome<Rack> {
            Outcome::Super
        }
    }

    impl awaitable::Superstate<Rack> for RackSuperstate<'_> {
        async fn call_handler<'ctx, 'data: 'ctx>(
            &mut self,
            _shared_storage: &mut Rack,
            _event: &RackEvent,
            _context: &mut (),
        ) -> Outcome<Rack> {
            Outcome::Super
        }

        fn same_state(&self, other: &RackSuperstate<'_>) -> bool {
            matches!(
                (self, other),
                (RackSuperstate::Slot(_), RackSuperstate::Slot(_))
                    | (RackSuperstate::Spare(_), RackSuperstate::Spare(_))
            )
        }
    }

    impl Submachine for Rack {
        type Event = RackEvent;
        type Mode = Awaitable;
        type EntryPoint = Infallible;

        fn __enter(entry_point: Infallible) -> (StateTarget<Self>, u32) {
            match entry_point {}
        }

        fn __superstate_initial_entries<'sub>(
            _superstate: &SubmachineSuperstate<'sub, Self>,
        ) -> <<Self as Machine>::Mounts as Mounts<Self>>::Entries
        where
            Self: 'sub,
        {
            <<Self as Machine>::Mounts as Mounts<Self>>::no_entries()
        }
    }

    /// The mount of the slot `Latch` in `Rack`.
    pub struct RackMountSlot;

    impl Mount<Rack> for RackMountSlot {
        type Child = Latch;
        const DEPTH: usize = 1;
        type Position = First;

        fn instance(storage: &mut Rack) -> Option<&mut Latch> {
            storage.slot.as_mut()
        }

        fn release(storage: &mut Rack) {
            storage.slot = None;
        }

        fn wrap_state(state: LatchState) -> RackState {
            RackState::Slot(state)
        }

        fn wrap_superstate<'sub>(
            node: SubmachineNode<SubmachineSuperstate<'sub, Latch>>,
        ) -> RackSuperstate<'sub>
        where
            Rack: 'sub,
            Latch: 'sub,
        {
            RackSuperstate::Slot(node)
        }
    }

    /// The mount of the spare `Latch` in `Rack`.
    pub struct RackMountSpare;

    impl Mount<Rack> for RackMountSpare {
        type Child = Latch;
        const DEPTH: usize = 1;
        type Position = Next<First>;

        fn instance(storage: &mut Rack) -> Option<&mut Latch> {
            storage.spare.as_mut()
        }

        fn release(storage: &mut Rack) {
            storage.spare = None;
        }

        fn wrap_state(state: LatchState) -> RackState {
            RackState::Spare(state)
        }

        fn wrap_superstate<'sub>(
            node: SubmachineNode<SubmachineSuperstate<'sub, Latch>>,
        ) -> RackSuperstate<'sub>
        where
            Rack: 'sub,
            Latch: 'sub,
        {
            RackSuperstate::Spare(node)
        }
    }

    impl AwaitableMount<Rack> for RackMountSlot {
        type ExitPoints = ExitPointHandled;

        async fn install<'ctx, 'data: 'ctx>(
            storage: &mut Rack,
            _context: &mut SubmachineContext<'ctx, 'data, Rack>,
        ) {
            if storage.slot.is_none() {
                storage.slot = Some(Latch::default());
            }
        }

        fn with_context<'ctx, 'data: 'ctx, O: AsyncContextOperation<Latch>>(
            context: &mut SubmachineContext<'ctx, 'data, Latch>,
            operation: O,
        ) -> impl Future<Output = O::Output> {
            operation.run(context)
        }
    }

    /// The slot mount declines every exit of its `Latch`.
    impl AwaitableExitPointHandler<Rack> for RackMountSlot {
        async fn call_exit_point_handler<'ctx, 'data: 'ctx>(
            _storage: &mut Rack,
            exit_point: LatchDone,
            _context: &mut SubmachineContext<'ctx, 'data, Rack>,
        ) -> Outcome<Rack> {
            match exit_point {
                LatchDone::Released => Outcome::Super,
            }
        }
    }

    impl AwaitableMount<Rack> for RackMountSpare {
        type ExitPoints = ExitPointHandled;

        async fn install<'ctx, 'data: 'ctx>(
            storage: &mut Rack,
            _context: &mut SubmachineContext<'ctx, 'data, Rack>,
        ) {
            if storage.spare.is_none() {
                storage.spare = Some(Latch::default());
            }
        }

        fn with_context<'ctx, 'data: 'ctx, O: AsyncContextOperation<Latch>>(
            context: &mut SubmachineContext<'ctx, 'data, Latch>,
            operation: O,
        ) -> impl Future<Output = O::Output> {
            operation.run(context)
        }
    }

    /// The spare mount answers every exit of its `Latch` with a transition to
    /// the slot `Latch` and an effect of 64.
    impl AwaitableExitPointHandler<Rack> for RackMountSpare {
        async fn call_exit_point_handler<'ctx, 'data: 'ctx>(
            _storage: &mut Rack,
            exit_point: LatchDone,
            _context: &mut SubmachineContext<'ctx, 'data, Rack>,
        ) -> Outcome<Rack> {
            match exit_point {
                LatchDone::Released => Outcome::Transition(
                    Target::State(StateTarget::new(RackState::Slot(LatchState::Held(
                        PinState::Idle,
                    )))),
                    64,
                ),
            }
        }
    }
}
