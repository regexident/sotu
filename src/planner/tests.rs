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

use crate::planner::{IllFormedLocal, common_region, is_ancestor, local_boundary};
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
