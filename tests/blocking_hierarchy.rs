mod common;

use std::iter::successors;

use common::tree::{
    Leaf, Node, Record, Tree, TreeState, depth_of, leaf_node, parent_of, state_for,
};
use proptest::{prop_assert_eq, prop_assume};
use sotu::StateTarget;
use sotu::blocking::StateExt;
use sotu::private::composite_target;
use test_strategy::proptest;

// MARK: Reference

// The reference is built only on `parent_of` and `depth_of`, so it shares no
// code with the algorithms under test.

fn reference_ancestors(node: Node) -> Vec<Node> {
    successors(parent_of(node), |ancestor| parent_of(*ancestor)).collect()
}

fn reference_ancestor_at_depth(node: Node, depth: usize) -> Node {
    successors(Some(node), |ancestor| parent_of(*ancestor))
        .find(|ancestor| depth_of(*ancestor) == depth)
        .expect("every depth up to the node's own has an ancestor")
}

// The handling node `H` lies `handler_level` levels above `source` and the
// target vertex `T` lies `target_level` levels above `target`. `A` is the
// deepest node that is an ancestor of, or the same node as, both of them.
fn reference_external_transition_path(
    source: Leaf,
    handler_level: usize,
    target: Leaf,
    target_level: usize,
) -> (usize, usize) {
    let source_node = leaf_node(source);
    let target_node = leaf_node(target);
    let handler = reference_ancestor_at_depth(source_node, depth_of(source_node) - handler_level);
    let vertex = reference_ancestor_at_depth(target_node, depth_of(target_node) - target_level);

    let handler_chain: Vec<Node> = successors(Some(handler), |node| parent_of(*node)).collect();
    let vertex_chain: Vec<Node> = successors(Some(vertex), |node| parent_of(*node)).collect();
    let common = handler_chain
        .iter()
        .find(|node| vertex_chain.contains(node))
        .copied();

    let boundary = match common {
        Some(node) if node == handler || node == vertex => depth_of(node) - 1,
        Some(node) => depth_of(node),
        None => 0,
    };

    (
        depth_of(source_node) - boundary,
        depth_of(target_node) - boundary,
    )
}

// A local transition handled by `H` exits and enters everything below `H`, so
// its boundary is the depth of `H`. It is well-formed only when `H` is a
// superstate and the target vertex `T` lies strictly inside `H`.
fn reference_local_transition_path(
    source: Leaf,
    handler_level: usize,
    target: Leaf,
) -> (usize, usize) {
    let source_node = leaf_node(source);
    let target_node = leaf_node(target);
    let handler = reference_ancestor_at_depth(source_node, depth_of(source_node) - handler_level);

    (
        depth_of(source_node) - depth_of(handler),
        depth_of(target_node) - depth_of(handler),
    )
}

// MARK: Depth

#[test]
fn depth_of_every_leaf() {
    assert_eq!(state_for(Leaf::A1).depth(), 2);
    assert_eq!(state_for(Leaf::B1).depth(), 3);
    assert_eq!(state_for(Leaf::B2).depth(), 3);
    assert_eq!(state_for(Leaf::C).depth(), 1);
}

// MARK: Transition Paths

#[proptest]
fn transition_path_matches_reference(
    source: Leaf,
    #[strategy(0usize..3)] handler_level: usize,
    target: Leaf,
    #[strategy(0usize..3)] target_level: usize,
) {
    let source_depth = depth_of(leaf_node(source));
    let target_depth = depth_of(leaf_node(target));

    prop_assume!(handler_level < source_depth);
    prop_assume!(target_level < target_depth);

    let mut source_state = state_for(source);
    let mut target_state = if target_level == 0 {
        StateTarget::from(state_for(target))
    } else {
        composite_target(state_for(target), target_depth - target_level)
    };

    prop_assert_eq!(
        source_state.transition_path(&mut target_state, source_depth - handler_level),
        reference_external_transition_path(source, handler_level, target, target_level)
    );
}

// Most generated inputs are ill-formed (a leaf handler, or a target vertex
// outside the handler), so the rejection limit is raised well above the
// default.
#[proptest(max_global_rejects = 65536)]
fn local_transition_path_matches_reference(
    source: Leaf,
    #[strategy(1usize..3)] handler_level: usize,
    target: Leaf,
    #[strategy(0usize..3)] target_level: usize,
) {
    let source_depth = depth_of(leaf_node(source));
    let target_depth = depth_of(leaf_node(target));

    prop_assume!(handler_level < source_depth);
    prop_assume!(target_level < target_depth);

    let handler = reference_ancestor_at_depth(leaf_node(source), source_depth - handler_level);
    let vertex = reference_ancestor_at_depth(leaf_node(target), target_depth - target_level);

    prop_assume!(vertex != handler && reference_ancestors(vertex).contains(&handler));

    let mut source_state = state_for(source);
    let mut target_state = if target_level == 0 {
        StateTarget::from(state_for(target))
    } else {
        composite_target(state_for(target), target_depth - target_level)
    };

    prop_assert_eq!(
        source_state.local_transition_path(&mut target_state, source_depth - handler_level),
        reference_local_transition_path(source, handler_level, target)
    );
}

// MARK: Level-wise Actions

#[test]
fn enter_runs_entry_actions_outermost_first() {
    let mut tree = Tree::default();
    let mut state = state_for(Leaf::B1);

    state.enter(&mut tree, &mut (), 3);

    assert_eq!(
        tree.trace,
        vec![
            Record::Entry(Node::A),
            Record::Entry(Node::B),
            Record::Entry(Node::B1),
        ]
    );
    assert_eq!(state, TreeState::B1 { visits: 2 });
}

#[test]
fn exit_runs_exit_actions_innermost_first() {
    let mut tree = Tree::default();
    let mut state = TreeState::B2 { visits: 0 };

    state.exit(&mut tree, &mut (), 3);

    assert_eq!(
        tree.trace,
        vec![
            Record::Exit(Node::B2),
            Record::Exit(Node::B),
            Record::Exit(Node::A),
        ]
    );
    assert_eq!(state, TreeState::B2 { visits: 20 });
}

#[test]
fn levels_beyond_depth_do_nothing() {
    let mut tree = Tree::default();

    TreeState::C.enter_level(&mut tree, &mut (), 1);
    TreeState::C.exit_level(&mut tree, &mut (), 1);

    assert!(tree.trace.is_empty());
}
