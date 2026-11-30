//! An awaitable machine with the hierarchy `top > {A > {A1, B > {B1, B2}}, C}`.
//!
//! The machine behaves exactly like [`Tree`](super::tree::Tree): it has the
//! same handlers and actions, appends the same [`Record`]s to
//! [`AsyncTree::trace`] and updates the local `visits` counters the same way.
//! Every handler, action and hook first counts a start (see [`starts`]), then
//! awaits [`pending_once`], so each step suspends once before it takes effect.
//! A step whose future is dropped during that await is counted as started but
//! leaves no [`Record`].

use std::cell::Cell;

use sotu::StateOrSuperstate;
use sotu::awaitable::{IntoStateMachine, State, Superstate};
use sotu::prelude::{Machine, Outcome, StateTarget, Target};

use super::pending_once::pending_once;
use super::tree::{Finished, Input, Leaf, Node, Record, leaf_node};

// MARK: Start Counter

// The test harness runs each test on its own thread, so concurrent tests never
// see each other's starts.
std::thread_local! {
    static STARTS: Cell<u32> = const { Cell::new(0) };
}

/// Return how many handlers, actions and hooks have started on the current
/// thread since the last [`reset_starts`].
///
/// A step counts as started before its first await, so a step that runs again
/// after its future was dropped counts twice.
pub fn starts() -> u32 {
    STARTS.get()
}

/// Reset the start count of the current thread to zero.
pub fn reset_starts() {
    STARTS.set(0);
}

fn count_start() {
    STARTS.set(STARTS.get() + 1);
}

// MARK: Machine

#[derive(Default, Eq, PartialEq, Debug)]
pub struct AsyncTree {
    pub trace: Vec<Record>,
}

// Deliberately not `Clone`: the traits must never need to copy a state.
#[derive(Eq, PartialEq, Debug)]
pub enum AsyncTreeState {
    A1,
    B1 { visits: u32 },
    B2 { visits: u32 },
    C,
}

#[derive(Eq, PartialEq, Debug)]
pub enum AsyncTreeSuperstate<'sub> {
    A,
    B { visits: &'sub mut u32 },
}

// MARK: Helpers

pub fn async_state_for(leaf: Leaf) -> AsyncTreeState {
    match leaf {
        Leaf::A1 => AsyncTreeState::A1,
        Leaf::B1 => AsyncTreeState::B1 { visits: 0 },
        Leaf::B2 => AsyncTreeState::B2 { visits: 0 },
        Leaf::C => AsyncTreeState::C,
    }
}

pub fn async_leaf_of(state: &AsyncTreeState) -> Leaf {
    match state {
        AsyncTreeState::A1 => Leaf::A1,
        AsyncTreeState::B1 { .. } => Leaf::B1,
        AsyncTreeState::B2 { .. } => Leaf::B2,
        AsyncTreeState::C => Leaf::C,
    }
}

fn node_of(node: StateOrSuperstate<'_, AsyncTreeState, AsyncTreeSuperstate<'_>>) -> Node {
    match node {
        StateOrSuperstate::State(state) => leaf_node(async_leaf_of(state)),
        StateOrSuperstate::Superstate(AsyncTreeSuperstate::A) => Node::A,
        StateOrSuperstate::Superstate(AsyncTreeSuperstate::B { .. }) => Node::B,
    }
}

// MARK: Machine Implementation

impl Machine for AsyncTree {
    type State = AsyncTreeState;
    type ExitPoint = Finished;
    type Effect = ();
    type Mounts = ();

    fn initial() -> StateTarget<Self> {
        AsyncTreeState::A1.into()
    }
}

impl From<AsyncTreeState> for StateTarget<AsyncTree> {
    fn from(leaf: AsyncTreeState) -> Self {
        StateTarget::new(leaf)
    }
}

impl From<AsyncTreeState> for Target<AsyncTree> {
    fn from(leaf: AsyncTreeState) -> Self {
        Target::State(StateTarget::new(leaf))
    }
}

impl IntoStateMachine for AsyncTree {
    type Event = Input;
    type Context<'ctx, 'data: 'ctx> = ();
    type Superstate<'sub> = AsyncTreeSuperstate<'sub>;

    async fn before_dispatch<'ctx, 'data: 'ctx>(
        &mut self,
        node: StateOrSuperstate<'_, Self::State, Self::Superstate<'_>>,
        _event: &Input,
        _context: &mut (),
    ) {
        count_start();
        pending_once().await;

        self.trace.push(Record::BeforeDispatch(node_of(node)));
    }

    async fn after_dispatch<'ctx, 'data: 'ctx>(
        &mut self,
        node: StateOrSuperstate<'_, Self::State, Self::Superstate<'_>>,
        _event: &Input,
        _context: &mut (),
    ) {
        count_start();
        pending_once().await;

        self.trace.push(Record::AfterDispatch(node_of(node)));
    }

    async fn before_transition<'ctx, 'data: 'ctx>(
        &mut self,
        source: &AsyncTreeState,
        target: &AsyncTreeState,
        _context: &mut (),
    ) {
        count_start();
        pending_once().await;

        self.trace.push(Record::BeforeTransition(
            async_leaf_of(source),
            async_leaf_of(target),
        ));
    }

    async fn after_transition<'ctx, 'data: 'ctx>(
        &mut self,
        source: &AsyncTreeState,
        target: &AsyncTreeState,
        _context: &mut (),
    ) {
        count_start();
        pending_once().await;

        self.trace.push(Record::AfterTransition(
            async_leaf_of(source),
            async_leaf_of(target),
        ));
    }
}

// MARK: Leaf States

impl State<AsyncTree> for AsyncTreeState {
    async fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut AsyncTree,
        event: &Input,
        _context: &mut (),
    ) -> Outcome<AsyncTree> {
        count_start();
        pending_once().await;

        shared_storage
            .trace
            .push(Record::Handler(leaf_node(async_leaf_of(self))));

        match *event {
            Input::Go(leaf) => Outcome::Transition(async_state_for(leaf).into(), ()),
            Input::ExternalFromLeaf(leaf) => Outcome::Transition(async_state_for(leaf).into(), ()),
            Input::Finish if matches!(self, AsyncTreeState::B1 { .. } | AsyncTreeState::C) => {
                Outcome::Transition(Target::ExitPoint(Finished::Done), ())
            }
            _ => Outcome::Super,
        }
    }

    async fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut AsyncTree,
        _context: &mut (),
    ) {
        count_start();
        pending_once().await;

        shared_storage
            .trace
            .push(Record::Entry(leaf_node(async_leaf_of(self))));

        if let AsyncTreeState::B1 { visits } | AsyncTreeState::B2 { visits } = self {
            *visits += 1;
        }
    }

    async fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut AsyncTree,
        _context: &mut (),
    ) {
        count_start();
        pending_once().await;

        shared_storage
            .trace
            .push(Record::Exit(leaf_node(async_leaf_of(self))));

        if let AsyncTreeState::B1 { visits } | AsyncTreeState::B2 { visits } = self {
            *visits += 10;
        }
    }

    fn superstate(&mut self) -> Option<AsyncTreeSuperstate<'_>> {
        match self {
            AsyncTreeState::A1 => Some(AsyncTreeSuperstate::A),
            AsyncTreeState::B1 { visits } | AsyncTreeState::B2 { visits } => {
                Some(AsyncTreeSuperstate::B { visits })
            }
            AsyncTreeState::C => None,
        }
    }
}

// MARK: Superstates

impl Superstate<AsyncTree> for AsyncTreeSuperstate<'_> {
    async fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut AsyncTree,
        event: &Input,
        _context: &mut (),
    ) -> Outcome<AsyncTree> {
        count_start();
        pending_once().await;

        match self {
            AsyncTreeSuperstate::A => {
                shared_storage.trace.push(Record::Handler(Node::A));

                match *event {
                    Input::LocalFromA(leaf) => {
                        Outcome::LocalTransition(async_state_for(leaf.into()).into(), ())
                    }
                    Input::ExternalFromA(leaf) => {
                        Outcome::Transition(async_state_for(leaf).into(), ())
                    }
                    _ => Outcome::Super,
                }
            }
            AsyncTreeSuperstate::B { .. } => {
                shared_storage.trace.push(Record::Handler(Node::B));

                match *event {
                    Input::ExternalFromB(leaf) => {
                        Outcome::Transition(async_state_for(leaf).into(), ())
                    }
                    _ => Outcome::Super,
                }
            }
        }
    }

    async fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut AsyncTree,
        _context: &mut (),
    ) {
        count_start();
        pending_once().await;

        match self {
            AsyncTreeSuperstate::A => shared_storage.trace.push(Record::Entry(Node::A)),
            AsyncTreeSuperstate::B { visits } => {
                shared_storage.trace.push(Record::Entry(Node::B));
                **visits += 1;
            }
        }
    }

    async fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut AsyncTree,
        _context: &mut (),
    ) {
        count_start();
        pending_once().await;

        match self {
            AsyncTreeSuperstate::A => shared_storage.trace.push(Record::Exit(Node::A)),
            AsyncTreeSuperstate::B { visits } => {
                shared_storage.trace.push(Record::Exit(Node::B));
                **visits += 10;
            }
        }
    }

    fn superstate(self) -> Option<Self> {
        match self {
            AsyncTreeSuperstate::A => None,
            AsyncTreeSuperstate::B { .. } => Some(AsyncTreeSuperstate::A),
        }
    }

    fn same_state(&self, other: &AsyncTreeSuperstate<'_>) -> bool {
        matches!(
            (self, other),
            (AsyncTreeSuperstate::A, AsyncTreeSuperstate::A)
                | (AsyncTreeSuperstate::B { .. }, AsyncTreeSuperstate::B { .. })
        )
    }
}
