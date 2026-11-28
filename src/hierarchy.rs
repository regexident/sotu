//! Depth and transition level computations over a state hierarchy.
//!
//! `transition_levels` and `external_path` hold the level arithmetic, which is
//! the same in every mode. The walks along the chain of superstates above a leaf state differ
//! between modes, so a macro generates them in the module that invokes it,
//! where the names `IntoStateMachine`, `State` and `Superstate` refer to that
//! mode's traits.
//!
//! `hierarchy_algorithms!` generates walks for a `superstate` method that
//! borrows the superstate mutably. Every recursive step borrows the next
//! superstate from the previous one, so at most one borrow of each chain is
//! live at a time.
//!
//! `owned_hierarchy_algorithms!` generates walks for a `superstate` method
//! that consumes the superstate and returns its parent. Every step replaces
//! the current superstate with its parent, so the walks are loops and keep at
//! most one superstate of each chain alive at a time.
//!
//! Depths count levels from the top: a top-level node has depth 1 and the
//! implicit top above all nodes has depth 0.
//!
//! A transition is handled by a node `H` on the chain of the active leaf and
//! names a target vertex `T`. Let `A` be the deepest node that is an ancestor
//! of, or the same node as, both `H` and `T`, or the implicit top if there is
//! none. An external transition exits and enters every level below a boundary
//! `b`. The boundary is the parent of `A` when `A` is `H` or `T`, so that `A`
//! is exited and entered itself, and is `A` otherwise. A local transition from
//! a composite `H` to a vertex strictly inside it uses `H` as its boundary, so
//! `H` stays active. A transition between two leaves is the case where `H` is
//! the active leaf and `T` is the target leaf.
//!
//! The deepest common ancestor of two leaves is found by climbing the deeper
//! chain until both are equally deep and then climbing both in lockstep,
//! comparing nodes with `same_state`. Each chain is walked once, so the cost
//! is linear in the depth of the hierarchy.

use crate::private::TransitionKind;

// MARK: Transition Levels

/// Return how many levels a transition exits and enters, as
/// `(exit_levels, enter_levels)`.
///
/// `leaf_depth` is the depth of the active leaf and `handler_depth` the depth
/// of the node on its chain that handles the transition. `target_depth` is the
/// depth of the target vertex and `target_leaf_depth` the depth of the leaf
/// that entering it ends in. `common_depth` is the depth of the deepest node
/// that is an ancestor of, or the same node as, both the handling node and the
/// target vertex, or `0` if there is none.
///
/// The exit levels count from the active leaf up to the boundary and the enter
/// levels count from the boundary down to the target leaf. For an external
/// transition the boundary is `common_depth - 1` when the common node is the
/// handling node or the target vertex, so that node is exited and entered, and
/// `common_depth` otherwise. For a well-formed local transition the boundary
/// is `handler_depth`.
///
/// The arguments must satisfy `1 <= handler_depth <= leaf_depth`,
/// `1 <= target_depth <= target_leaf_depth` and
/// `common_depth <= min(handler_depth, target_depth)`.
///
/// A local transition is well-formed when the handling node is not a leaf, the
/// target vertex lies strictly inside it, and so the common node is the
/// handling node. Violating this is a logic error: debug builds panic, and
/// release builds treat the transition as an external one.
///
/// # Panics
///
/// Panics in debug builds if `kind` is [`TransitionKind::Local`] and the
/// handling node is the active leaf, the target vertex is outside the handling
/// node, or the target vertex is the handling node.
pub(crate) fn transition_levels(
    leaf_depth: usize,
    target_leaf_depth: usize,
    handler_depth: usize,
    target_depth: usize,
    common_depth: usize,
    kind: TransitionKind,
) -> (usize, usize) {
    let external_boundary = if common_depth == handler_depth || common_depth == target_depth {
        common_depth - 1
    } else {
        common_depth
    };

    let boundary = match kind {
        TransitionKind::External => external_boundary,
        TransitionKind::Local => {
            debug_assert!(
                handler_depth != leaf_depth,
                "local transition from a leaf state"
            );
            debug_assert!(
                common_depth == handler_depth,
                "local transition to a target outside its source"
            );
            debug_assert!(
                target_depth != handler_depth,
                "local transition to its own source"
            );

            let well_formed = handler_depth != leaf_depth
                && common_depth == handler_depth
                && target_depth > handler_depth;

            if well_formed {
                handler_depth
            } else {
                external_boundary
            }
        }
    };

    (leaf_depth - boundary, target_leaf_depth - boundary)
}

/// Return how many levels an external transition exits and enters, as
/// `(exit_levels, enter_levels)`.
///
/// The transition is handled by the node at `handler_depth` on the chain of
/// the source leaf, which has depth `source_depth`. A `handler_depth` of `0`
/// or beyond `source_depth` names no handling node. `target_inside_handler`
/// reports whether the target leaf, at `target_depth`, is the handling node or
/// lies below it. In that case the handling node and every level below it are
/// exited and entered again. Otherwise the transition takes the levels of the
/// local transition between the same leaves, which `local` holds.
pub(crate) fn external_path(
    source_depth: usize,
    target_depth: usize,
    handler_depth: usize,
    target_inside_handler: bool,
    local: (usize, usize),
) -> (usize, usize) {
    let names_handler = handler_depth != 0 && handler_depth <= source_depth;

    if names_handler && target_inside_handler {
        return (
            source_depth - handler_depth + 1,
            target_depth - handler_depth + 1,
        );
    }

    local
}

// MARK: Borrowing Walks

/// Generate the hierarchy algorithms in the invoking module.
///
/// The invoking module must have `IntoStateMachine`, `State` and `Superstate`
/// in scope, naming the traits of one mode.
macro_rules! hierarchy_algorithms {
    () => {
        /// Return the depth of `state`, counting itself.
        pub(crate) fn state_depth<M: IntoStateMachine>(state: &mut M::State) -> usize {
            match state.superstate() {
                Some(mut superstate) => 1 + superstate_depth::<M>(&mut superstate),
                None => 1,
            }
        }

        /// Return the depth of `superstate`, counting itself.
        pub(crate) fn superstate_depth<M: IntoStateMachine>(
            superstate: &mut M::Superstate<'_>,
        ) -> usize {
            match superstate.superstate() {
                Some(mut parent) => 1 + superstate_depth::<M>(&mut parent),
                None => 1,
            }
        }

        /// Return how many levels a local transition from `source` to `target`
        /// exits and enters, as `(exit_levels, enter_levels)`.
        pub(crate) fn transition_path<M: IntoStateMachine>(
            source: &mut M::State,
            target: &mut M::State,
        ) -> (usize, usize) {
            let source_depth = state_depth::<M>(source);
            let target_depth = state_depth::<M>(target);

            let common_depth = if source.same_state(target) {
                source_depth
            } else {
                leaf_common_depth::<M>(source, source_depth, target, target_depth)
            };

            crate::hierarchy::transition_levels(
                source_depth,
                target_depth,
                source_depth,
                target_depth,
                common_depth,
                crate::private::TransitionKind::External,
            )
        }

        /// Return how many levels an external transition from `source` to
        /// `target`, handled by the node at `handler_depth`, exits and enters,
        /// as `(exit_levels, enter_levels)`.
        ///
        /// A `handler_depth` of `0` or beyond the depth of `source` names no
        /// handling node, so the transition is treated as a local one.
        pub(crate) fn external_transition_path<M: IntoStateMachine>(
            source: &mut M::State,
            target: &mut M::State,
            handler_depth: usize,
        ) -> (usize, usize) {
            let source_depth = state_depth::<M>(source);
            let target_depth = state_depth::<M>(target);

            let target_inside_handler = if handler_depth == source_depth {
                source.same_state(target)
            } else if (1..source_depth).contains(&handler_depth) && target_depth > handler_depth {
                // Both depths exceed `handler_depth`, so both leaves have a
                // superstate.
                match (source.superstate(), target.superstate()) {
                    (Some(mut source_superstate), Some(mut target_superstate)) => {
                        same_ancestor_at_depth::<M>(
                            &mut source_superstate,
                            source_depth - 1,
                            &mut target_superstate,
                            target_depth - 1,
                            handler_depth,
                        )
                    }
                    _ => false,
                }
            } else {
                false
            };

            let local = transition_path::<M>(source, target);

            crate::hierarchy::external_path(
                source_depth,
                target_depth,
                handler_depth,
                target_inside_handler,
                local,
            )
        }

        /// Return the depth of the deepest node that is an ancestor of both
        /// `source` and `target`, or `0` if there is none.
        ///
        /// `source` and `target` are distinct leaves at `source_depth` and
        /// `target_depth`.
        fn leaf_common_depth<M: IntoStateMachine>(
            source: &mut M::State,
            source_depth: usize,
            target: &mut M::State,
            target_depth: usize,
        ) -> usize {
            // A leaf of depth 1 has no superstate, so its only common ancestor
            // with any other leaf is the implicit top at depth 0.
            match (source.superstate(), target.superstate()) {
                (Some(mut source_superstate), Some(mut target_superstate)) => {
                    common_ancestor_depth::<M>(
                        &mut source_superstate,
                        source_depth - 1,
                        &mut target_superstate,
                        target_depth - 1,
                    )
                }
                _ => 0,
            }
        }

        /// Return the depth of the deepest superstate that is an ancestor of,
        /// or the same node as, both `first` and `second`, or `0` if there is
        /// none.
        ///
        /// `first_depth` and `second_depth` are the depths of the two
        /// superstates.
        fn common_ancestor_depth<M: IntoStateMachine>(
            first: &mut M::Superstate<'_>,
            first_depth: usize,
            second: &mut M::Superstate<'_>,
            second_depth: usize,
        ) -> usize {
            if first_depth > second_depth {
                return match first.superstate() {
                    Some(mut parent) => common_ancestor_depth::<M>(
                        &mut parent,
                        first_depth - 1,
                        second,
                        second_depth,
                    ),
                    None => 0,
                };
            }

            if second_depth > first_depth {
                return match second.superstate() {
                    Some(mut parent) => common_ancestor_depth::<M>(
                        first,
                        first_depth,
                        &mut parent,
                        second_depth - 1,
                    ),
                    None => 0,
                };
            }

            if first.same_state(second) {
                return first_depth;
            }

            match (first.superstate(), second.superstate()) {
                (Some(mut first_parent), Some(mut second_parent)) => common_ancestor_depth::<M>(
                    &mut first_parent,
                    first_depth - 1,
                    &mut second_parent,
                    second_depth - 1,
                ),
                _ => 0,
            }
        }

        /// Return whether the ancestors of `first` and `second` at `depth` are
        /// the same node.
        ///
        /// `first_depth` and `second_depth` are the depths of the two
        /// superstates and must not be smaller than `depth`.
        fn same_ancestor_at_depth<M: IntoStateMachine>(
            first: &mut M::Superstate<'_>,
            first_depth: usize,
            second: &mut M::Superstate<'_>,
            second_depth: usize,
            depth: usize,
        ) -> bool {
            if first_depth > depth {
                return match first.superstate() {
                    Some(mut parent) => same_ancestor_at_depth::<M>(
                        &mut parent,
                        first_depth - 1,
                        second,
                        second_depth,
                        depth,
                    ),
                    None => false,
                };
            }

            if second_depth > depth {
                return match second.superstate() {
                    Some(mut parent) => same_ancestor_at_depth::<M>(
                        first,
                        first_depth,
                        &mut parent,
                        second_depth - 1,
                        depth,
                    ),
                    None => false,
                };
            }

            first.same_state(second)
        }
    };
}

pub(crate) use hierarchy_algorithms;

// MARK: Owned Walks

/// Generate the hierarchy algorithms in the invoking module for a mode whose
/// `Superstate::superstate` consumes the superstate.
///
/// The invoking module must have `IntoStateMachine`, `State` and `Superstate`
/// in scope, naming the traits of one mode.
#[cfg(feature = "async")]
macro_rules! owned_hierarchy_algorithms {
    () => {
        /// Return the depth of `state`, counting itself.
        pub(crate) fn state_depth<M: IntoStateMachine>(state: &mut M::State) -> usize {
            match state.superstate() {
                Some(superstate) => 1 + superstate_depth::<M>(superstate),
                None => 1,
            }
        }

        /// Return the depth of `superstate`, counting itself.
        pub(crate) fn superstate_depth<M: IntoStateMachine>(
            superstate: M::Superstate<'_>,
        ) -> usize {
            let mut depth = 1;
            let mut current = superstate.superstate();

            while let Some(parent) = current {
                depth += 1;
                current = parent.superstate();
            }

            depth
        }

        /// Return how many levels a local transition from `source` to `target`
        /// exits and enters, as `(exit_levels, enter_levels)`.
        pub(crate) fn transition_path<M: IntoStateMachine>(
            source: &mut M::State,
            target: &mut M::State,
        ) -> (usize, usize) {
            let source_depth = state_depth::<M>(source);
            let target_depth = state_depth::<M>(target);

            let common_depth = if source.same_state(target) {
                source_depth
            } else {
                leaf_common_depth::<M>(source, source_depth, target, target_depth)
            };

            crate::hierarchy::transition_levels(
                source_depth,
                target_depth,
                source_depth,
                target_depth,
                common_depth,
                crate::private::TransitionKind::External,
            )
        }

        /// Return how many levels an external transition from `source` to
        /// `target`, handled by the node at `handler_depth`, exits and enters,
        /// as `(exit_levels, enter_levels)`.
        ///
        /// A `handler_depth` of `0` or beyond the depth of `source` names no
        /// handling node, so the transition is treated as a local one.
        pub(crate) fn external_transition_path<M: IntoStateMachine>(
            source: &mut M::State,
            target: &mut M::State,
            handler_depth: usize,
        ) -> (usize, usize) {
            let source_depth = state_depth::<M>(source);
            let target_depth = state_depth::<M>(target);

            let target_inside_handler = if handler_depth == source_depth {
                source.same_state(target)
            } else if (1..source_depth).contains(&handler_depth) && target_depth > handler_depth {
                // Both depths exceed `handler_depth`, so both leaves have a
                // superstate.
                let source_handler = source.superstate().and_then(|superstate| {
                    superstate_at_depth::<M>(superstate, source_depth - 1, handler_depth)
                });
                let target_ancestor = target.superstate().and_then(|superstate| {
                    superstate_at_depth::<M>(superstate, target_depth - 1, handler_depth)
                });

                match (source_handler, target_ancestor) {
                    (Some(handler), Some(ancestor)) => handler.same_state(&ancestor),
                    _ => false,
                }
            } else {
                false
            };

            let local = transition_path::<M>(source, target);

            crate::hierarchy::external_path(
                source_depth,
                target_depth,
                handler_depth,
                target_inside_handler,
                local,
            )
        }

        /// Return the depth of the deepest node that is an ancestor of both
        /// `source` and `target`, or `0` if there is none.
        ///
        /// `source` and `target` are distinct leaves at `source_depth` and
        /// `target_depth`.
        fn leaf_common_depth<M: IntoStateMachine>(
            source: &mut M::State,
            source_depth: usize,
            target: &mut M::State,
            target_depth: usize,
        ) -> usize {
            // A leaf of depth 1 has no superstate, so its only common ancestor
            // with any other leaf is the implicit top at depth 0.
            match (source.superstate(), target.superstate()) {
                (Some(source_superstate), Some(target_superstate)) => common_ancestor_depth::<M>(
                    source_superstate,
                    source_depth - 1,
                    target_superstate,
                    target_depth - 1,
                ),
                _ => 0,
            }
        }

        /// Return the ancestor of `superstate` at `depth`, or `None` if the
        /// chain ends above `depth`.
        ///
        /// `superstate_depth` is the depth of `superstate` and must not be
        /// smaller than `depth`. A `depth` equal to it returns `superstate`.
        fn superstate_at_depth<'sub, M: IntoStateMachine>(
            mut superstate: M::Superstate<'sub>,
            superstate_depth: usize,
            depth: usize,
        ) -> Option<M::Superstate<'sub>> {
            for _ in depth..superstate_depth {
                superstate = superstate.superstate()?;
            }

            Some(superstate)
        }

        /// Return the depth of the deepest superstate that is an ancestor of,
        /// or the same node as, both `first` and `second`, or `0` if there is
        /// none.
        ///
        /// `first_depth` and `second_depth` are the depths of the two
        /// superstates.
        fn common_ancestor_depth<M: IntoStateMachine>(
            first: M::Superstate<'_>,
            first_depth: usize,
            second: M::Superstate<'_>,
            second_depth: usize,
        ) -> usize {
            let mut depth = first_depth.min(second_depth);

            let (Some(mut first), Some(mut second)) = (
                superstate_at_depth::<M>(first, first_depth, depth),
                superstate_at_depth::<M>(second, second_depth, depth),
            ) else {
                return 0;
            };

            loop {
                if first.same_state(&second) {
                    return depth;
                }

                let (Some(first_parent), Some(second_parent)) =
                    (first.superstate(), second.superstate())
                else {
                    return 0;
                };

                first = first_parent;
                second = second_parent;
                depth -= 1;
            }
        }
    };
}

#[cfg(feature = "async")]
pub(crate) use owned_hierarchy_algorithms;

// MARK: Tests

#[cfg(test)]
mod tests {
    use super::transition_levels;
    use crate::private::TransitionKind::{External, Local};

    #[test]
    fn self_transition_of_a_leaf_takes_one_level() {
        assert_eq!(transition_levels(3, 3, 3, 3, 3, External), (1, 1));
    }

    #[test]
    fn transition_between_leaves_stops_below_common_ancestor() {
        assert_eq!(transition_levels(3, 2, 3, 2, 1, External), (2, 1));
    }

    #[test]
    fn ancestor_target_is_exited_and_entered() {
        assert_eq!(transition_levels(3, 2, 3, 1, 1, External), (3, 2));
    }

    #[test]
    fn external_transition_into_handler_reenters_it() {
        assert_eq!(transition_levels(3, 3, 1, 3, 1, External), (3, 3));
    }

    #[test]
    fn local_transition_stays_inside_handler() {
        assert_eq!(transition_levels(3, 3, 1, 3, 1, Local), (2, 2));
    }

    #[test]
    fn transition_without_common_ancestor_exits_every_level() {
        assert_eq!(transition_levels(2, 1, 1, 1, 0, External), (2, 1));
    }

    #[test]
    fn transition_out_of_handler_stops_below_common_ancestor() {
        assert_eq!(transition_levels(3, 3, 2, 3, 1, External), (2, 2));
    }

    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "local transition from a leaf state")]
    fn local_transition_from_leaf_panics() {
        transition_levels(3, 3, 3, 3, 2, Local);
    }

    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "local transition to a target outside its source")]
    fn local_transition_to_outside_target_panics() {
        transition_levels(3, 2, 2, 2, 1, Local);
    }

    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "local transition to its own source")]
    fn local_transition_to_own_source_panics() {
        transition_levels(3, 3, 1, 1, 1, Local);
    }

    #[cfg(not(debug_assertions))]
    #[test]
    fn local_transition_from_leaf_falls_back_to_external() {
        assert_eq!(transition_levels(3, 3, 3, 3, 2, Local), (1, 1));
    }

    #[cfg(not(debug_assertions))]
    #[test]
    fn local_transition_to_outside_target_falls_back_to_external() {
        assert_eq!(transition_levels(3, 2, 2, 2, 1, Local), (2, 1));
    }

    #[cfg(not(debug_assertions))]
    #[test]
    fn local_transition_to_own_source_falls_back_to_external() {
        assert_eq!(transition_levels(3, 3, 1, 1, 1, Local), (3, 3));
    }
}
