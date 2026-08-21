//! Tests of the planner on a hand-written hierarchy with three levels of
//! composite states and two composite states that share a parent.
//!
//! ```plain
//! top region
//!   Idle
//!   Outer (composite)
//!     Middle (composite)
//!       Near
//!       Inner (composite)
//!         Deep
//!     Other (composite)
//!       Side
//!   Elsewhere (composite)
//!     Far
//! ```

use std::vec;
use std::vec::Vec;

use crate::planner::{
    IllFormedLocal, Region, choice_boundary, common_region, entry_path, exit_path, is_ancestor,
    local_boundary, vertex_region,
};
use crate::target::Vertex;
use crate::{CompositeNode, HistoryKind, Machine, Never, StateKind, StateNode, Target};

struct Tree;

#[derive(Clone, Eq, PartialEq, Debug)]
enum TreeState {
    Idle,
    Near,
    Deep,
    Side,
    Far,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
enum TreeComposite {
    Outer,
    Middle,
    Inner,
    Other,
    Elsewhere,
}

use TreeComposite::{Elsewhere, Inner, Middle, Other, Outer};

impl Machine for Tree {
    type State = TreeState;
    type CompositeState = TreeComposite;
    type Choice = Never;
    type SubmachineEntry = Never;
    type History = ();
    type Event = ();
    type Context<'ctx, 'data: 'ctx> = ();
    type Effect = Never;
    type Error = Never;
    type EntryPoint = Never;
    type ExitPoint = Never;

    fn initial() -> Target<Self> {
        Target::state(TreeState::Idle)
    }

    fn entry_point(entry_point: Never) -> Target<Self> {
        match entry_point {}
    }

    fn choice_parent(choice: &Never) -> Option<TreeComposite> {
        match *choice {}
    }
}

impl StateNode<Tree> for TreeState {
    fn parent(&self) -> Option<TreeComposite> {
        match self {
            Self::Idle => None,
            Self::Near => Some(Middle),
            Self::Deep => Some(Inner),
            Self::Side => Some(Other),
            Self::Far => Some(Elsewhere),
        }
    }

    fn kind(&self) -> StateKind {
        StateKind::Simple
    }
}

impl CompositeNode<Tree> for TreeComposite {
    fn parent(self) -> Option<Self> {
        match self {
            Outer | Elsewhere => None,
            Middle | Other => Some(Outer),
            Inner => Some(Middle),
        }
    }

    fn initial(self) -> Target<Tree> {
        Target::state(TreeState::Deep)
    }

    fn history(self) -> Option<HistoryKind> {
        None
    }

    fn history_default(self) -> Option<Target<Tree>> {
        None
    }
}

/// Collects the composite states that a segment exits.
fn exits(active: &TreeState, boundary: Region<Tree>) -> Vec<TreeComposite> {
    exit_path::<Tree>(active.parent(), boundary).collect()
}

/// Collects the composite states that a segment enters.
fn entries(boundary: Region<Tree>, target: Region<Tree>) -> Vec<TreeComposite> {
    entry_path::<Tree>(boundary, target).collect()
}

/// Plans an external segment and returns its boundary, exit path and entry
/// path. The source and the target are the regions of the two vertices.
fn external(
    active: &TreeState,
    source: Region<Tree>,
    target: Region<Tree>,
) -> (Region<Tree>, Vec<TreeComposite>, Vec<TreeComposite>) {
    let boundary = common_region::<Tree>(source, target);

    (boundary, exits(active, boundary), entries(boundary, target))
}

// MARK: Ancestor

// uml[verify sm.meta.ancestor-operation]
#[test]
fn every_region_is_an_ancestor_of_itself() {
    for region in [None, Some(Outer), Some(Middle), Some(Inner), Some(Other)] {
        assert!(is_ancestor::<Tree>(region, region), "{region:?}");
    }
}

// uml[verify sm.meta.ancestor-operation]
#[test]
fn every_containing_region_is_an_ancestor() {
    assert!(is_ancestor::<Tree>(Some(Inner), Some(Middle)));
    assert!(is_ancestor::<Tree>(Some(Inner), Some(Outer)));
    assert!(is_ancestor::<Tree>(Some(Middle), Some(Outer)));
    assert!(is_ancestor::<Tree>(Some(Other), Some(Outer)));
    assert!(is_ancestor::<Tree>(Some(Inner), None));
    assert!(is_ancestor::<Tree>(Some(Elsewhere), None));

    // A leaf has the composite states of its parent chain as ancestors.
    let leaf = TreeState::Deep.parent();

    assert!(is_ancestor::<Tree>(leaf, Some(Inner)));
    assert!(is_ancestor::<Tree>(leaf, Some(Middle)));
    assert!(is_ancestor::<Tree>(leaf, Some(Outer)));
    assert!(is_ancestor::<Tree>(leaf, None));

    let shallow_leaf = TreeState::Near.parent();

    assert!(is_ancestor::<Tree>(shallow_leaf, Some(Middle)));
    assert!(is_ancestor::<Tree>(shallow_leaf, Some(Outer)));
}

// uml[verify sm.meta.ancestor-operation]
#[test]
fn siblings_and_substates_are_no_ancestors() {
    assert!(!is_ancestor::<Tree>(Some(Middle), Some(Other)));
    assert!(!is_ancestor::<Tree>(Some(Other), Some(Middle)));
    assert!(!is_ancestor::<Tree>(Some(Outer), Some(Elsewhere)));

    // A containing state is no ancestor of a state inside it, read the other
    // way round.
    assert!(!is_ancestor::<Tree>(Some(Outer), Some(Middle)));
    assert!(!is_ancestor::<Tree>(Some(Middle), Some(Inner)));
    assert!(!is_ancestor::<Tree>(None, Some(Outer)));

    // The leaf `Idle` is in the top region, which no composite state contains.
    let top_leaf = TreeState::Idle.parent();

    assert!(!is_ancestor::<Tree>(top_leaf, Some(Outer)));
    // The leaf `Side` is in `Other`, which is not below `Middle`.
    assert!(!is_ancestor::<Tree>(TreeState::Side.parent(), Some(Middle)));
}

// MARK: Vertex region

#[test]
fn vertex_region_is_the_region_that_contains_the_vertex() {
    let vertices = [
        (
            "simple state",
            Vertex::<Tree>::State(TreeState::Deep),
            Some(Inner),
        ),
        (
            "state in the top region",
            Vertex::State(TreeState::Idle),
            None,
        ),
        ("composite state", Vertex::Composite(Inner), Some(Middle)),
        (
            "composite state in the top region",
            Vertex::Composite(Outer),
            None,
        ),
        ("history target", Vertex::History(Inner), Some(Inner)),
    ];

    for (name, vertex, region) in vertices {
        assert_eq!(vertex_region::<Tree>(&vertex), region, "{name}");
    }
}

#[test]
fn vertex_region_of_the_terminate_vertex_is_the_top_region() {
    assert_eq!(vertex_region::<Tree>(&Vertex::Terminate), None);
}

// MARK: Common ancestor

// uml[verify sm.meta.least-common-ancestor-region]
#[test]
fn common_region_of_two_vertices_is_the_innermost_shared_region() {
    // The regions of the vertices `Middle` and `Other`, which are siblings.
    assert_eq!(
        common_region::<Tree>(Middle.parent(), Other.parent()),
        Some(Outer)
    );
    // `Outer` contains `Deep`, so the answer is the region that holds `Outer`.
    assert_eq!(
        common_region::<Tree>(Outer.parent(), TreeState::Deep.parent()),
        None
    );
    // `Middle` contains `Deep`, so the answer is the region that holds `Middle`.
    assert_eq!(
        common_region::<Tree>(TreeState::Deep.parent(), Middle.parent()),
        Some(Outer)
    );
    // Leaves in the branches `Outer` and `Elsewhere` share the top region.
    assert_eq!(
        common_region::<Tree>(TreeState::Side.parent(), TreeState::Far.parent()),
        None
    );
    // Two leaves in the same composite state share that state.
    assert_eq!(
        common_region::<Tree>(TreeState::Deep.parent(), TreeState::Deep.parent()),
        Some(Inner)
    );
}

// uml[verify sm.meta.least-common-ancestor-state]
#[test]
fn common_region_of_two_composite_states_is_the_nearest_composite_state() {
    // Neither state contains the other, so the nearest container wins.
    assert_eq!(common_region::<Tree>(Some(Inner), Some(Other)), Some(Outer));
    // The second state contains the first, so the result is the second.
    assert_eq!(
        common_region::<Tree>(Some(Inner), Some(Middle)),
        Some(Middle)
    );
    // The first state contains the second, so the result is the first.
    assert_eq!(common_region::<Tree>(Some(Outer), Some(Inner)), Some(Outer));
    // No composite state contains both states.
    assert_eq!(common_region::<Tree>(Some(Inner), Some(Elsewhere)), None);
    assert_eq!(common_region::<Tree>(Some(Elsewhere), Some(Inner)), None);
    assert_eq!(common_region::<Tree>(None, Some(Inner)), None);
}

// MARK: Boundary table

// uml[verify sm.evt.exit-to-common-ancestor]
// uml[verify sm.evt.enter-below-common-ancestor]
#[test]
fn siblings_exit_the_source_and_enter_the_target() {
    // `Middle` and `Other` are siblings, and `Deep` is active.
    let (boundary, exited, entered) = external(&TreeState::Deep, Middle.parent(), Other.parent());

    assert_eq!(boundary, Some(Outer));
    assert_eq!(exited, [Inner, Middle]);
    assert_eq!(entered, []);
}

// uml[verify sm.evt.exit-to-common-ancestor]
// uml[verify sm.evt.enter-below-common-ancestor]
#[test]
fn siblings_below_different_parents_use_the_top_region_as_boundary() {
    // From the leaf `Deep` to the leaf `Far`.
    let (boundary, exited, entered) = external(
        &TreeState::Deep,
        TreeState::Deep.parent(),
        TreeState::Far.parent(),
    );

    assert_eq!(boundary, None);
    assert_eq!(exited, [Inner, Middle, Outer]);
    assert_eq!(entered, [Elsewhere]);

    // From the leaf `Idle` to the leaf `Deep`.
    let (boundary, exited, entered) = external(
        &TreeState::Idle,
        TreeState::Idle.parent(),
        TreeState::Deep.parent(),
    );

    assert_eq!(boundary, None);
    assert_eq!(exited, []);
    assert_eq!(entered, [Outer, Middle, Inner]);
}

// uml[verify sm.evt.exit-to-common-ancestor]
// uml[verify sm.evt.enter-below-common-ancestor]
#[test]
fn external_self_transition_exits_the_source_and_leaves_its_entry_to_the_target() {
    // `Middle` to `Middle`. The target vertex is not part of the entry path.
    let (boundary, exited, entered) = external(&TreeState::Deep, Middle.parent(), Middle.parent());

    assert_eq!(boundary, Some(Outer));
    assert_eq!(exited, [Inner, Middle]);
    assert_eq!(entered, []);

    // `Deep` to `Deep`.
    let (boundary, exited, entered) = external(
        &TreeState::Deep,
        TreeState::Deep.parent(),
        TreeState::Deep.parent(),
    );

    assert_eq!(boundary, Some(Inner));
    assert_eq!(exited, []);
    assert_eq!(entered, []);
}

// uml[verify sm.evt.exit-to-common-ancestor]
// uml[verify sm.evt.enter-below-common-ancestor]
#[test]
fn external_transition_into_a_substate_exits_and_reenters_the_source() {
    // `Outer` to `Deep`, external.
    let (boundary, exited, entered) =
        external(&TreeState::Deep, Outer.parent(), TreeState::Deep.parent());

    assert_eq!(boundary, None);
    assert_eq!(exited, [Inner, Middle, Outer]);
    assert_eq!(entered, [Outer, Middle, Inner]);

    // `Middle` to `Near`, external, with `Near` active.
    let (boundary, exited, entered) =
        external(&TreeState::Near, Middle.parent(), TreeState::Near.parent());

    assert_eq!(boundary, Some(Outer));
    assert_eq!(exited, [Middle]);
    assert_eq!(entered, [Middle]);
}

// uml[verify sm.evt.exit-to-common-ancestor]
// uml[verify sm.evt.enter-below-common-ancestor]
#[test]
fn local_transition_into_a_substate_keeps_the_source_composite_state() {
    // `Outer` to `Deep`, local.
    let boundary = local_boundary::<Tree>(Outer, TreeState::Deep.parent());

    assert_eq!(boundary, Ok(Some(Outer)));

    let boundary = boundary.unwrap_or(None);

    assert_eq!(exits(&TreeState::Deep, boundary), [Inner, Middle]);
    assert_eq!(entries(boundary, TreeState::Deep.parent()), [Middle, Inner]);

    // `Outer` to `Near`, local, with `Near` active.
    let boundary = local_boundary::<Tree>(Outer, TreeState::Near.parent()).unwrap_or(None);

    assert_eq!(boundary, Some(Outer));
    assert_eq!(exits(&TreeState::Near, boundary), [Middle]);
    assert_eq!(entries(boundary, TreeState::Near.parent()), [Middle]);
}

// uml[verify sm.evt.exit-to-common-ancestor]
// uml[verify sm.evt.enter-below-common-ancestor]
#[test]
fn transition_to_a_containing_state_exits_it_and_leaves_its_entry_to_the_target() {
    // `Deep` to `Middle`. The target vertex is not part of the entry path.
    let (boundary, exited, entered) =
        external(&TreeState::Deep, TreeState::Deep.parent(), Middle.parent());

    assert_eq!(boundary, Some(Outer));
    assert_eq!(exited, [Inner, Middle]);
    assert_eq!(entered, []);

    // `Deep` to `Outer`.
    let (boundary, exited, entered) =
        external(&TreeState::Deep, TreeState::Deep.parent(), Outer.parent());

    assert_eq!(boundary, None);
    assert_eq!(exited, [Inner, Middle, Outer]);
    assert_eq!(entered, []);
}

// MARK: Local boundary

#[test]
fn local_boundary_is_the_source_if_it_properly_contains_the_target() {
    // `Middle` to `Deep`, to the composite state `Inner`, to `Near` and to the
    // history target of `Middle`, which lies in the region of `Middle`.
    for target in [
        TreeState::Deep.parent(),
        Inner.parent(),
        TreeState::Near.parent(),
        Some(Middle),
    ] {
        assert_eq!(local_boundary::<Tree>(Middle, target), Ok(Some(Middle)));
    }
}

#[test]
fn local_boundary_reports_a_target_that_the_source_does_not_properly_contain() {
    let targets = [
        // `Middle` itself.
        ("itself", Middle.parent()),
        // `Other`, a sibling.
        ("sibling", Other.parent()),
        // `Outer`, a state that contains the source.
        ("container", Outer.parent()),
        // `Side`, a leaf of the sibling.
        ("leaf of sibling", TreeState::Side.parent()),
        // `Far`, a leaf in another branch.
        ("leaf elsewhere", TreeState::Far.parent()),
        // `Idle`, a leaf in the top region.
        ("leaf in top region", TreeState::Idle.parent()),
    ];

    for (name, target) in targets {
        assert_eq!(
            local_boundary::<Tree>(Middle, target),
            Err(IllFormedLocal),
            "{name}"
        );
    }
}

// MARK: Choice boundary

/// Returns the boundary of the segment that starts at a choice in `position`
/// and goes to `target`, and the composite states that the segment exits.
fn after_choice(
    position: Region<Tree>,
    target: &Target<Tree>,
) -> (Region<Tree>, Vec<TreeComposite>) {
    let boundary = choice_boundary::<Tree>(position, target);

    (boundary, exit_path::<Tree>(position, boundary).collect())
}

#[test]
fn choice_boundary_keeps_the_containing_composite_state_for_a_target_inside_it() {
    let inside = Target::<Tree>::state(TreeState::Deep);

    assert_eq!(after_choice(Some(Inner), &inside), (Some(Inner), vec![]));
}

#[test]
fn choice_boundary_exits_the_composite_states_up_to_the_region_of_the_target() {
    let sibling_branch = Target::<Tree>::state(TreeState::Side);
    let other_tree = Target::<Tree>::state(TreeState::Far);
    let top = Target::<Tree>::state(TreeState::Idle);

    assert_eq!(
        after_choice(Some(Inner), &sibling_branch),
        (Some(Outer), vec![Inner, Middle])
    );
    assert_eq!(
        after_choice(Some(Inner), &other_tree),
        (None, vec![Inner, Middle, Outer])
    );
    assert_eq!(
        after_choice(Some(Inner), &top),
        (None, vec![Inner, Middle, Outer])
    );
}

#[test]
fn choice_boundary_of_the_containing_composite_state_as_target_exits_it() {
    let itself = Target::<Tree>::composite(Inner);

    assert_eq!(
        after_choice(Some(Inner), &itself),
        (Some(Middle), vec![Inner])
    );
}

#[test]
fn choice_boundary_of_a_choice_in_the_top_region_exits_nothing() {
    let target = Target::<Tree>::composite(Elsewhere);

    assert_eq!(after_choice(None, &target), (None, vec![]));
}

#[test]
fn choice_boundary_of_the_terminate_vertex_is_the_position_and_exits_nothing() {
    let terminate = Target::<Tree>::terminate();

    assert_eq!(after_choice(Some(Inner), &terminate), (Some(Inner), vec![]));
}

// MARK: Paths

#[test]
fn exit_path_is_empty_if_the_active_leaf_is_in_the_boundary_region() {
    assert_eq!(exits(&TreeState::Deep, Some(Inner)), []);
    assert_eq!(exits(&TreeState::Idle, None), []);
}

#[test]
fn exit_path_stops_below_the_boundary() {
    assert_eq!(exits(&TreeState::Deep, Some(Middle)), [Inner]);
    assert_eq!(exits(&TreeState::Deep, Some(Outer)), [Inner, Middle]);
}

#[test]
fn entry_path_stops_at_the_target_region() {
    assert_eq!(entries(None, Some(Elsewhere)), [Elsewhere]);
    assert_eq!(entries(Some(Outer), Some(Middle)), [Middle]);
    assert_eq!(entries(Some(Middle), Some(Middle)), []);
    assert_eq!(entries(Some(Outer), Some(Inner)), [Middle, Inner]);
}
