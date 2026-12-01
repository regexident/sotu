mod common;

use core::convert::Infallible;

use common::tree::{
    Finished, InnerLeaf, Input, Leaf, Node, Record, Tree, TreeState, TreeSuperstate, state_for,
};
use sotu::blocking::{IntoStateMachine, State, StateExt, Superstate};
use sotu::prelude::{Machine, Outcome, StateTarget, Target};
use sotu::private::{Dispatched, NodeOutcome, TransitionKind};
use sotu::{Decision, StateOrSuperstate};

// MARK: Chain Machine

// A chain `Top > Middle > Leaf` whose leaf produces the signals that mounts
// emit, which the handler-based `Tree` machine cannot express.

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
enum ChainNode {
    Leaf,
    Middle,
    Top,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
enum ChainRecord {
    BeforeDispatch(ChainNode),
    Handler(ChainNode),
    AfterDispatch(ChainNode),
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
enum ChainInput {
    Unaddressed,
    Defer(usize),
    External(usize),
    Terminate(Option<usize>),
}

#[derive(Default)]
struct Chain {
    trace: Vec<ChainRecord>,
}

#[derive(Eq, PartialEq, Debug)]
enum ChainState {
    Leaf,
}

enum ChainSuperstate {
    Middle,
    Top,
}

fn chain_node_of(node: StateOrSuperstate<'_, ChainState, ChainSuperstate>) -> ChainNode {
    match node {
        StateOrSuperstate::State(ChainState::Leaf) => ChainNode::Leaf,
        StateOrSuperstate::Superstate(ChainSuperstate::Middle) => ChainNode::Middle,
        StateOrSuperstate::Superstate(ChainSuperstate::Top) => ChainNode::Top,
    }
}

impl Machine for Chain {
    type State = ChainState;
    type ExitPoint = Infallible;
    type Effect = ();
    type Mounts = ();

    fn initial() -> StateTarget<Self> {
        ChainState::Leaf.into()
    }
}

impl From<ChainState> for StateTarget<Chain> {
    fn from(leaf: ChainState) -> Self {
        StateTarget::new(leaf)
    }
}

impl From<ChainState> for Target<Chain> {
    fn from(leaf: ChainState) -> Self {
        Target::State(StateTarget::new(leaf))
    }
}

impl IntoStateMachine for Chain {
    type Event = ChainInput;
    type Context<'ctx, 'data: 'ctx> = ();
    type Superstate<'sub> = ChainSuperstate;

    fn before_dispatch<'ctx, 'data: 'ctx>(
        &mut self,
        node: StateOrSuperstate<'_, ChainState, ChainSuperstate>,
        _event: &ChainInput,
        _context: &mut (),
    ) {
        self.trace
            .push(ChainRecord::BeforeDispatch(chain_node_of(node)));
    }

    fn after_dispatch<'ctx, 'data: 'ctx>(
        &mut self,
        node: StateOrSuperstate<'_, ChainState, ChainSuperstate>,
        _event: &ChainInput,
        _context: &mut (),
    ) {
        self.trace
            .push(ChainRecord::AfterDispatch(chain_node_of(node)));
    }
}

impl State<Chain> for ChainState {
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Chain,
        _event: &ChainInput,
        _context: &mut (),
    ) -> Outcome<Chain> {
        Outcome::Super
    }

    fn superstate(&mut self) -> Option<ChainSuperstate> {
        Some(ChainSuperstate::Middle)
    }

    fn __is_addressed(&self, event: ChainInput) -> (bool, ChainInput) {
        (event != ChainInput::Unaddressed, event)
    }

    fn __dispatch<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Chain,
        event: ChainInput,
        _context: &mut (),
    ) -> Dispatched<Chain, ChainInput> {
        shared_storage
            .trace
            .push(ChainRecord::Handler(ChainNode::Leaf));

        let outcome = match event {
            ChainInput::Unaddressed => NodeOutcome::Super,
            ChainInput::Defer(mount_offset) => NodeOutcome::DeferToMount { mount_offset },
            ChainInput::External(handler_offset) => NodeOutcome::Transition {
                target: ChainState::Leaf.into(),
                kind: TransitionKind::External,
                handler_offset,
                exits: Some(()),
            },
            ChainInput::Terminate(handler_offset) => NodeOutcome::Terminate {
                exits: Some(()),
                handler_offset,
            },
        };

        Dispatched { outcome, event }
    }
}

impl Superstate<Chain> for ChainSuperstate {
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Chain,
        _event: &ChainInput,
        _context: &mut (),
    ) -> Outcome<Chain> {
        match self {
            ChainSuperstate::Middle => {
                shared_storage
                    .trace
                    .push(ChainRecord::Handler(ChainNode::Middle));

                Outcome::Super
            }
            ChainSuperstate::Top => {
                shared_storage
                    .trace
                    .push(ChainRecord::Handler(ChainNode::Top));

                Outcome::Handled
            }
        }
    }

    fn superstate(&mut self) -> Option<ChainSuperstate> {
        match self {
            ChainSuperstate::Middle => Some(ChainSuperstate::Top),
            ChainSuperstate::Top => None,
        }
    }

    fn same_state(&self, other: &ChainSuperstate) -> bool {
        core::mem::discriminant(self) == core::mem::discriminant(other)
    }
}

// MARK: Helpers

/// The target, locality and handler depth that `decision` reports.
fn parts<M: Machine>(decision: &Decision<M>) -> (Option<&Target<M>>, bool, usize) {
    (
        decision.target(),
        decision.is_local(),
        decision.handler_depth(),
    )
}

fn run_tree(leaf: Leaf, input: Input) -> (Decision<Tree>, Vec<Record>) {
    let mut tree = Tree::default();
    let result = state_for(leaf).handle(&mut tree, input, &mut ());

    (result, tree.trace)
}

fn run_chain(input: ChainInput) -> (Decision<Chain>, Vec<ChainRecord>) {
    let mut chain = Chain::default();
    let result = ChainState::Leaf.handle(&mut chain, input, &mut ());

    (result, chain.trace)
}

fn tree_node_records(node: Node) -> [Record; 3] {
    [
        Record::BeforeDispatch(node),
        Record::Handler(node),
        Record::AfterDispatch(node),
    ]
}

fn chain_node_records(node: ChainNode) -> [ChainRecord; 3] {
    [
        ChainRecord::BeforeDispatch(node),
        ChainRecord::Handler(node),
        ChainRecord::AfterDispatch(node),
    ]
}

// MARK: Tree Tests

#[test]
fn event_bubbles_to_top_with_hooks_around_each_node() {
    let (result, trace) = run_tree(Leaf::B1, Input::Ignore);

    assert_eq!(parts(&result), (None, false, 0));
    assert_eq!(
        trace,
        [
            tree_node_records(Node::B1),
            tree_node_records(Node::B),
            tree_node_records(Node::A),
        ]
        .concat(),
    );
}

#[test]
fn first_non_super_outcome_wins() {
    let (result, trace) = run_tree(Leaf::B1, Input::LocalFromA(InnerLeaf::A1));

    let expected = Target::State(StateTarget::new(TreeState::A1));

    assert_eq!(parts(&result), (Some(&expected), true, 1));
    assert_eq!(
        trace,
        [
            tree_node_records(Node::B1),
            tree_node_records(Node::B),
            tree_node_records(Node::A),
        ]
        .concat(),
    );

    // Starting at the superstate `B` visits only `B` and `A`, and the depth
    // still counts from the top rather than from the starting node.
    let mut tree = Tree::default();
    let mut visits = 0;
    let mut superstate = TreeSuperstate::B {
        visits: &mut visits,
    };
    let result = sotu::blocking::SuperstateExt::handle(
        &mut superstate,
        &mut tree,
        Input::LocalFromA(InnerLeaf::A1),
        &mut (),
    );

    assert_eq!(parts(&result), (Some(&expected), true, 1));
    assert_eq!(
        tree.trace,
        [tree_node_records(Node::B), tree_node_records(Node::A)].concat(),
    );
}

#[test]
fn external_transition_reports_handler_depth() {
    let (result, trace) = run_tree(Leaf::B1, Input::ExternalFromB(Leaf::B2));

    let expected = Target::State(StateTarget::new(TreeState::B2 { visits: 0 }));

    assert_eq!(parts(&result), (Some(&expected), false, 2));
    assert_eq!(
        trace,
        [tree_node_records(Node::B1), tree_node_records(Node::B)].concat(),
    );
}

#[test]
fn leaf_exit_reports_leaf_depth() {
    let (result, trace) = run_tree(Leaf::C, Input::Finish);

    assert_eq!(
        parts(&result),
        (Some(&Target::ExitPoint(Finished::Done)), false, 1),
    );
    assert_eq!(trace, tree_node_records(Node::C));
}

// MARK: Chain Tests

#[test]
fn unaddressed_nodes_are_skipped_without_hooks() {
    let (result, trace) = run_chain(ChainInput::Unaddressed);

    assert_eq!(parts(&result), (None, false, 1));
    assert_eq!(
        trace,
        [
            chain_node_records(ChainNode::Middle),
            chain_node_records(ChainNode::Top),
        ]
        .concat(),
    );
}

#[test]
fn defer_to_mount_skips_intermediate_nodes() {
    let (result, trace) = run_chain(ChainInput::Defer(2));

    assert_eq!(parts(&result), (None, false, 1));
    assert_eq!(
        trace,
        [
            chain_node_records(ChainNode::Leaf),
            chain_node_records(ChainNode::Top),
        ]
        .concat(),
    );
}

#[test]
fn handler_offset_moves_handling_depth() {
    let (result, trace) = run_chain(ChainInput::External(1));

    let expected = Target::State(StateTarget::new(ChainState::Leaf));

    assert_eq!(parts(&result), (Some(&expected), false, 2));
    assert_eq!(trace, chain_node_records(ChainNode::Leaf));
}

#[test]
fn terminate_reports_deciding_node_depth() {
    let (result, trace) = run_chain(ChainInput::Terminate(None));

    assert_eq!(parts(&result), (Some(&Target::Terminate), false, 3));
    assert_eq!(trace, chain_node_records(ChainNode::Leaf));
}

#[test]
fn terminate_with_handler_offset_reports_handling_depth() {
    let (result, trace) = run_chain(ChainInput::Terminate(Some(1)));

    assert_eq!(parts(&result), (Some(&Target::Terminate), false, 2));
    assert_eq!(trace, chain_node_records(ChainNode::Leaf));
}

#[test]
fn oversized_defer_offset_drops_event() {
    let (result, trace) = run_chain(ChainInput::Defer(3));

    assert_eq!(parts(&result), (None, false, 0));
    assert_eq!(trace, chain_node_records(ChainNode::Leaf));
}
