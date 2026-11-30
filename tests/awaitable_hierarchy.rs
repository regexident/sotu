#![cfg(feature = "async")]

mod common;

use common::async_tree::AsyncTree;
use common::async_tree::AsyncTreeState;
use common::async_tree::async_state_for;
use common::tree::InnerLeaf;
use common::tree::Input;
use common::tree::Leaf;
use common::tree::Node;
use common::tree::Record;
use common::tree::Tree;
use common::tree::depth_of;
use common::tree::leaf_node;
use common::tree::parent_of;
use common::tree::state_for;
use futures::executor::block_on;
use proptest::{prop_assert_eq, prop_assume};
use sotu::awaitable::StateExt as _;
use sotu::blocking::StateExt as _;
use sotu::private::composite_target;
use sotu::{Decision, Machine, StateTarget, Target};
use std::iter::successors;
use test_strategy::proptest;

// MARK: Depth

#[test]
fn depth_of_every_leaf() {
    assert_eq!(async_state_for(Leaf::A1).depth(), 2);
    assert_eq!(async_state_for(Leaf::B1).depth(), 3);
    assert_eq!(async_state_for(Leaf::B2).depth(), 3);
    assert_eq!(async_state_for(Leaf::C).depth(), 1);
}

// MARK: Transition Paths

// The blocking algorithms are the reference: both modes describe the same
// hierarchy, so they must agree on every path.

// The node at `depth` on the path from the tree's top to `node`, which is
// `node` itself at its own depth.
fn ancestor_at_depth(node: Node, depth: usize) -> Node {
    successors(Some(node), |ancestor| parent_of(*ancestor))
        .find(|ancestor| depth_of(*ancestor) == depth)
        .expect("every depth up to the node's own has an ancestor")
}

// Whether `vertex` is a proper descendant of `handler`.
fn is_strictly_inside(vertex: Node, handler: Node) -> bool {
    successors(parent_of(vertex), |ancestor| parent_of(*ancestor))
        .any(|ancestor| ancestor == handler)
}

// A target that names the ancestor `target_level` levels above `leaf`, or `leaf`
// itself for level 0.
fn target_at_level<M: Machine>(
    leaf: M::State,
    leaf_depth: usize,
    target_level: usize,
) -> StateTarget<M> {
    if target_level == 0 {
        StateTarget::new(leaf)
    } else {
        composite_target(leaf, leaf_depth - target_level)
    }
}

#[proptest]
fn transition_path_matches_blocking(
    source: Leaf,
    #[strategy(0usize..3)] handler_level: usize,
    target: Leaf,
    #[strategy(0usize..3)] target_level: usize,
) {
    let source_depth = depth_of(leaf_node(source));
    let target_depth = depth_of(leaf_node(target));

    prop_assume!(target_level < target_depth);

    // A level at or above the depth of `source` yields the handler depth `0`,
    // which names no handling node.
    let handler_depth = source_depth.saturating_sub(handler_level);
    let mut async_source = async_state_for(source);
    let mut async_target = target_at_level(async_state_for(target), target_depth, target_level);
    let mut blocking_source = state_for(source);
    let mut blocking_target = target_at_level(state_for(target), target_depth, target_level);

    prop_assert_eq!(
        async_source.transition_path(&mut async_target, handler_depth),
        blocking_source.transition_path(&mut blocking_target, handler_depth)
    );
}

// Most generated inputs are ill-formed (a leaf handler, or a target vertex
// outside the handler), so the rejection limit is raised well above the
// default.
#[proptest(max_global_rejects = 65536)]
fn local_transition_path_matches_blocking(
    source: Leaf,
    #[strategy(1usize..3)] handler_level: usize,
    target: Leaf,
    #[strategy(0usize..3)] target_level: usize,
) {
    let source_depth = depth_of(leaf_node(source));
    let target_depth = depth_of(leaf_node(target));

    prop_assume!(handler_level < source_depth);
    prop_assume!(target_level < target_depth);

    // The target vertex must lie strictly inside the handling node.
    let handler = ancestor_at_depth(leaf_node(source), source_depth - handler_level);
    let vertex = ancestor_at_depth(leaf_node(target), target_depth - target_level);

    prop_assume!(is_strictly_inside(vertex, handler));

    let handler_depth = source_depth - handler_level;
    let mut async_source = async_state_for(source);
    let mut async_target = target_at_level(async_state_for(target), target_depth, target_level);
    let mut blocking_source = state_for(source);
    let mut blocking_target = target_at_level(state_for(target), target_depth, target_level);

    prop_assert_eq!(
        async_source.local_transition_path(&mut async_target, handler_depth),
        blocking_source.local_transition_path(&mut blocking_target, handler_depth)
    );
}

// MARK: Level-wise Actions

#[test]
fn enter_awaits_entry_actions_outermost_first() {
    let mut tree = AsyncTree::default();
    let mut state = async_state_for(Leaf::B1);

    block_on(state.enter(&mut tree, &mut (), 3));

    assert_eq!(
        tree.trace,
        vec![
            Record::Entry(Node::A),
            Record::Entry(Node::B),
            Record::Entry(Node::B1),
        ]
    );
    assert_eq!(state, AsyncTreeState::B1 { visits: 2 });
}

#[test]
fn exit_awaits_exit_actions_innermost_first() {
    let mut tree = AsyncTree::default();
    let mut state = async_state_for(Leaf::B1);

    block_on(state.exit(&mut tree, &mut (), 3));

    assert_eq!(
        tree.trace,
        vec![
            Record::Exit(Node::B1),
            Record::Exit(Node::B),
            Record::Exit(Node::A),
        ]
    );
    assert_eq!(state, AsyncTreeState::B1 { visits: 20 });
}

// MARK: Dispatch

/// The target, locality and handler depth that `decision` reports.
fn parts<M: Machine>(decision: &Decision<M>) -> (Option<&Target<M>>, bool, usize) {
    (
        decision.target(),
        decision.is_local(),
        decision.handler_depth(),
    )
}

fn run_async_tree(leaf: Leaf, input: Input) -> (Decision<AsyncTree>, Vec<Record>) {
    let mut tree = AsyncTree::default();
    let result = block_on(async_state_for(leaf).handle(&mut tree, input, &mut ()));

    (result, tree.trace)
}

fn blocking_trace(leaf: Leaf, input: Input) -> Vec<Record> {
    let mut tree = Tree::default();
    state_for(leaf).handle(&mut tree, input, &mut ());

    tree.trace
}

fn node_records(node: Node) -> [Record; 3] {
    [
        Record::BeforeDispatch(node),
        Record::Handler(node),
        Record::AfterDispatch(node),
    ]
}

#[test]
fn event_bubbles_to_top_with_awaited_hooks() {
    let (result, trace) = run_async_tree(Leaf::B1, Input::Ignore);

    assert_eq!(parts(&result), (None, false, 0));
    assert_eq!(
        trace,
        [
            node_records(Node::B1),
            node_records(Node::B),
            node_records(Node::A),
        ]
        .concat(),
    );
    assert_eq!(trace, blocking_trace(Leaf::B1, Input::Ignore));
}

#[test]
fn first_non_super_outcome_wins() {
    let (result, trace) = run_async_tree(Leaf::B1, Input::LocalFromA(InnerLeaf::A1));

    let expected = Target::State(StateTarget::new(AsyncTreeState::A1));

    assert_eq!(parts(&result), (Some(&expected), true, 1));
    assert_eq!(
        trace,
        [
            node_records(Node::B1),
            node_records(Node::B),
            node_records(Node::A),
        ]
        .concat(),
    );
    assert_eq!(
        trace,
        blocking_trace(Leaf::B1, Input::LocalFromA(InnerLeaf::A1))
    );
}
