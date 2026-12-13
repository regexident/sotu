//! The mounts of a machine and the operations that are generic over them.
//!
//! Each mount of a generated machine is a hidden boundary type that implements
//! [`Mount`] and describes only what is specific to the mount: the mounted
//! machine, the depth of the mount node, how to reach the instance in the
//! parent's storage, and how to wrap the mounted machine's states and
//! superstates. Everything that works the same for every mount lives here, as
//! operations over those boundary types.
//!
//! The mounts of a machine form a list of nested pairs, `(First, (Second, ()))`,
//! which is the machine's [`Machine::Mounts`](crate::Machine::Mounts) set and
//! implements [`Mounts`] through [`MountList`]. The records of the set hold the
//! records of the mounted machines as opaque values: a parent never inspects a
//! child record and reaches it only through the child's own [`Mounts`]
//! operations.
//!
//! A record of the mounted machine at position `n` of the list is stored as
//! `RecordSum::There(..)` nested `n` times around a `RecordSum::Here(..)`. The
//! [`Route`] implementations of [`First`] and [`Next`] build that nesting from
//! the position that a mount names, and the [`MountList`] walks take it apart
//! again, so a list of any length needs no generated code.
//!
//! No operation panics. A variant that can not occur at a list position
//! returns the neutral value of the operation, and the uninhabited
//! [`RecordEnd`] at the end of a list is matched with an empty `match`.

use core::marker::PhantomData;

use crate::event::SubEvent;
use crate::{Machine, StateTarget, SubmachineNode};

use super::{
    EntryStep, EntryVertex, ExitProgress, MountEntry, MountExits, Mounts, RecordEnd, RecordSum,
    Submachine, SubmachineSuperstate, composite_target, entry_target, lift_entries,
};

#[cfg(feature = "async")]
mod awaitable;
mod blocking;

#[cfg(feature = "async")]
pub use awaitable::{
    AsyncContextOperation, AwaitableExitPointHandler, AwaitableExitPointPolicy, AwaitableMount,
    AwaitableMountList, AwaitableMountOps, AwaitableParent, await_entry_effect,
    await_next_due_exit,
};
pub use blocking::{
    BlockingMount, BlockingMountList, BlockingMountOps, ContextOperation, ExitPointHandled,
    ExitPointHandler, ExitPointPolicy, ExitPointless, InnerExitStep, run_entry_effect,
    run_next_due_exit,
};

// MARK: Child Types

/// The exit record of the machine that the mount `B` mounts in `P`.
pub type ChildExits<B, P> =
    <<<B as Mount<P>>::Child as Machine>::Mounts as Mounts<<B as Mount<P>>::Child>>::Exits;

/// The entry record of the machine that the mount `B` mounts in `P`.
pub type ChildEntries<B, P> =
    <<<B as Mount<P>>::Child as Machine>::Mounts as Mounts<<B as Mount<P>>::Child>>::Entries;

/// The effect type of the machine that the mount `B` mounts in `P`.
pub type ChildEffect<B, P> = <<B as Mount<P>>::Child as Machine>::Effect;

// MARK: Mount

/// A boundary between the machine `P` and a machine that `P` mounts.
///
/// The implementing type is a hidden marker that the generator declares once
/// per mount node. It carries no data.
pub trait Mount<P: Submachine> {
    /// The machine that the mount node holds.
    type Child: Submachine<Event: SubEvent<<P as Submachine>::Event>>;

    /// The depth of the mount node in `P`, where a top-level node has depth 1.
    const DEPTH: usize;

    /// The place of the mount in the mount list of `P`, [`First`] or
    /// [`Next`].
    type Position;

    /// Borrow the mounted instance in `storage`, or return `None` while an
    /// instance field is vacant.
    fn instance(storage: &mut P) -> Option<&mut Self::Child>;

    /// Release the field that holds the mounted instance in `storage`.
    fn release(storage: &mut P);

    /// Return the state of `P` that holds the leaf `state` of the mounted
    /// machine.
    fn wrap_state(state: <Self::Child as Machine>::State) -> <P as Machine>::State;

    /// Return the superstate of `P` that holds `node`, a node of the mounted
    /// machine.
    fn wrap_superstate<'sub>(
        node: SubmachineNode<SubmachineSuperstate<'sub, Self::Child>>,
    ) -> SubmachineSuperstate<'sub, P>
    where
        P: 'sub,
        Self::Child: 'sub;
}

// MARK: Positions

/// The position of the first mount in a mount list.
pub struct First;

/// The position of the mount that follows the one at `Position`'s tail, that
/// is, the position `Position` in the tail of a mount list.
pub struct Next<Position>(PhantomData<Position>);

/// Wrapping of the records of the mount `B` into the records of the mount list
/// `L` of `P`.
///
/// A position implements it for the lists in which the mount sits at that
/// position, so the wrapped record is the one variant of the list's sums that
/// belongs to `B`.
pub trait Route<P: Submachine, B: Mount<P>, L: MountList<P>> {
    /// Return the record of `L` that holds the exit record `child` of the
    /// mounted machine.
    fn inner_exits(child: ChildExits<B, P>) -> L::InnerExits;

    /// Return the record of `L` that holds the entry record `entry` of the
    /// mounted machine.
    fn inner_entries(entry: MountEntry<ChildEffect<B, P>, ChildEntries<B, P>>) -> L::InnerEntries;
}

impl<P: Submachine, B: Mount<P>, T: MountList<P>> Route<P, B, (B, T)> for First {
    fn inner_exits(child: ChildExits<B, P>) -> <(B, T) as MountList<P>>::InnerExits {
        RecordSum::Here(child)
    }

    fn inner_entries(
        entry: MountEntry<ChildEffect<B, P>, ChildEntries<B, P>>,
    ) -> <(B, T) as MountList<P>>::InnerEntries {
        RecordSum::Here(entry)
    }
}

impl<P: Submachine, B: Mount<P>, H: Mount<P>, T: MountList<P>, Position: Route<P, B, T>>
    Route<P, B, (H, T)> for Next<Position>
{
    fn inner_exits(child: ChildExits<B, P>) -> <(H, T) as MountList<P>>::InnerExits {
        RecordSum::There(Position::inner_exits(child))
    }

    fn inner_entries(
        entry: MountEntry<ChildEffect<B, P>, ChildEntries<B, P>>,
    ) -> <(H, T) as MountList<P>>::InnerEntries {
        RecordSum::There(Position::inner_entries(entry))
    }
}

// MARK: Mount Lists

/// A list of mounts, written as nested pairs that end in `()`, together with
/// the sums of records that the list's [`Mounts`] implementation stores.
///
/// `InnerExits` is the sum of the exit records of the mounted machines and
/// `InnerEntries` the sum of their entry records, each variant holding the
/// record of the machine at one position of the list. The list's own exit and
/// entry records wrap those sums.
pub trait MountList<P: Machine>: Mounts<P> {
    /// The sum of the exit records of the mounted machines.
    type InnerExits;

    /// The sum of the entry records of the mounted machines.
    type InnerEntries;

    /// Return a record that holds no effect of its own and `inner` as the
    /// record of a mounted machine.
    fn wrap_exits(inner: Self::InnerExits) -> <Self as Mounts<P>>::Exits;

    /// Store `inner` as the record of a mounted machine in `exits` and leave
    /// the own effect of `exits` as it is.
    fn set_inner_exits(exits: &mut <Self as Mounts<P>>::Exits, inner: Self::InnerExits);

    /// Return an entry record that holds `inner` as the record of a mounted
    /// machine.
    fn wrap_entries(inner: Self::InnerEntries) -> <Self as Mounts<P>>::Entries;

    /// Return whether an effect of `inner` is due at `progress`.
    ///
    /// `progress.outermost` already says whether the effect of the mounted
    /// machine's mount node is the outermost effect of the transition.
    fn inner_is_due(inner: &Self::InnerExits, progress: ExitProgress) -> bool;

    /// Return whether `inner` holds no effect that has not run.
    fn inner_is_spent(inner: &Self::InnerExits) -> bool;

    /// Return what runs after the level at `depth` was entered, or `None` if
    /// `inner` says nothing about that level and the levels of a machine
    /// without mounts apply.
    fn inner_entry_step(
        inner: &Self::InnerEntries,
        depth: usize,
        vertex_depth: usize,
        leaf_depth: usize,
    ) -> Option<EntryStep>;

    /// Merge `added` into `current` if both hold the record of the same
    /// mounted machine, and leave `current` as it is otherwise.
    fn merge_inner_entries(current: &mut Self::InnerEntries, added: Self::InnerEntries);

    /// Borrow the record of a mounted machine in `exits`, or return `None` if
    /// `exits` holds none.
    fn inner_exits_mut(exits: &mut <Self as Mounts<P>>::Exits) -> Option<&mut Self::InnerExits>;

    /// Remove the record of a mounted machine from `exits` and leave the own
    /// effect of `exits` as it is.
    fn clear_inner_exits(exits: &mut <Self as Mounts<P>>::Exits);

    /// Borrow the record of a mounted machine in `entries`, or return `None` if
    /// `entries` holds none.
    fn inner_entries_mut(
        entries: &mut <Self as Mounts<P>>::Entries,
    ) -> Option<&mut Self::InnerEntries>;
}

/// The end of a mount list holds no mounted machine, so every sum of records
/// is uninhabited.
impl<P: Machine> MountList<P> for () {
    type InnerExits = RecordEnd;
    type InnerEntries = RecordEnd;

    fn wrap_exits(inner: Self::InnerExits) -> <Self as Mounts<P>>::Exits {
        match inner {}
    }

    fn set_inner_exits(_exits: &mut <Self as Mounts<P>>::Exits, inner: Self::InnerExits) {
        match inner {}
    }

    fn wrap_entries(inner: Self::InnerEntries) -> <Self as Mounts<P>>::Entries {
        match inner {}
    }

    fn inner_is_due(inner: &Self::InnerExits, _progress: ExitProgress) -> bool {
        match *inner {}
    }

    fn inner_is_spent(inner: &Self::InnerExits) -> bool {
        match *inner {}
    }

    fn inner_entry_step(
        inner: &Self::InnerEntries,
        _depth: usize,
        _vertex_depth: usize,
        _leaf_depth: usize,
    ) -> Option<EntryStep> {
        match *inner {}
    }

    fn merge_inner_entries(current: &mut Self::InnerEntries, _added: Self::InnerEntries) {
        match *current {}
    }

    fn inner_exits_mut(_exits: &mut <Self as Mounts<P>>::Exits) -> Option<&mut Self::InnerExits> {
        None
    }

    fn clear_inner_exits(_exits: &mut <Self as Mounts<P>>::Exits) {}

    fn inner_entries_mut(
        _entries: &mut <Self as Mounts<P>>::Entries,
    ) -> Option<&mut Self::InnerEntries> {
        None
    }
}

impl<P: Submachine, H: Mount<P>, T: MountList<P>> MountList<P> for (H, T) {
    type InnerExits = RecordSum<ChildExits<H, P>, T::InnerExits>;
    type InnerEntries =
        RecordSum<MountEntry<ChildEffect<H, P>, ChildEntries<H, P>>, T::InnerEntries>;

    fn wrap_exits(inner: Self::InnerExits) -> <Self as Mounts<P>>::Exits {
        MountExits {
            own: None,
            inner: Some(inner),
        }
    }

    fn set_inner_exits(exits: &mut <Self as Mounts<P>>::Exits, inner: Self::InnerExits) {
        exits.inner = Some(inner);
    }

    fn wrap_entries(inner: Self::InnerEntries) -> <Self as Mounts<P>>::Entries {
        Some(inner)
    }

    fn inner_is_due(inner: &Self::InnerExits, progress: ExitProgress) -> bool {
        match inner {
            RecordSum::Here(child_exits) => {
                progress.active_depth >= H::DEPTH
                    && <<H::Child as Machine>::Mounts as Mounts<H::Child>>::has_due_exit(
                        child_exits,
                        ExitProgress {
                            active_depth: progress.active_depth.saturating_sub(H::DEPTH),
                            boundary_depth: progress.boundary_depth.saturating_sub(H::DEPTH),
                            outermost: progress.outermost,
                        },
                    )
            }
            RecordSum::There(tail) => T::inner_is_due(tail, progress),
        }
    }

    fn inner_is_spent(inner: &Self::InnerExits) -> bool {
        match inner {
            RecordSum::Here(child_exits) => {
                <<H::Child as Machine>::Mounts as Mounts<H::Child>>::is_spent(child_exits)
            }
            RecordSum::There(tail) => T::inner_is_spent(tail),
        }
    }

    fn inner_entry_step(
        inner: &Self::InnerEntries,
        depth: usize,
        vertex_depth: usize,
        leaf_depth: usize,
    ) -> Option<EntryStep> {
        match inner {
            RecordSum::Here(entry) => {
                if entry.effect.is_some() && depth == H::DEPTH {
                    Some(EntryStep::EntryEffect)
                } else if depth > H::DEPTH {
                    let child_leaf_depth = leaf_depth.saturating_sub(H::DEPTH);
                    let child_vertex_depth = entry
                        .vertex
                        .depth(vertex_depth.saturating_sub(H::DEPTH), child_leaf_depth);

                    Some(
                        <<H::Child as Machine>::Mounts as Mounts<H::Child>>::entry_step(
                            &entry.inner,
                            depth - H::DEPTH,
                            child_vertex_depth,
                            child_leaf_depth,
                        ),
                    )
                } else {
                    None
                }
            }
            RecordSum::There(tail) => T::inner_entry_step(tail, depth, vertex_depth, leaf_depth),
        }
    }

    fn merge_inner_entries(current: &mut Self::InnerEntries, added: Self::InnerEntries) {
        match (current, added) {
            (RecordSum::Here(current), RecordSum::Here(added)) => {
                <<H::Child as Machine>::Mounts as Mounts<H::Child>>::merge_entries(
                    &mut current.inner,
                    added.inner,
                );
            }
            (RecordSum::There(current), RecordSum::There(added)) => {
                T::merge_inner_entries(current, added);
            }
            _ => {}
        }
    }

    fn inner_exits_mut(exits: &mut <Self as Mounts<P>>::Exits) -> Option<&mut Self::InnerExits> {
        exits.inner.as_mut()
    }

    fn clear_inner_exits(exits: &mut <Self as Mounts<P>>::Exits) {
        exits.inner = None;
    }

    fn inner_entries_mut(
        entries: &mut <Self as Mounts<P>>::Entries,
    ) -> Option<&mut Self::InnerEntries> {
        entries.as_mut()
    }
}

// MARK: List Mounts

/// The records of a machine with mounts hold its own effect next to the sum of
/// the records of its mounted machines.
impl<P: Submachine, H: Mount<P>, T: MountList<P>> Mounts<P> for (H, T) {
    type Exits = MountExits<P::Effect, <Self as MountList<P>>::InnerExits>;
    type Entries = Option<<Self as MountList<P>>::InnerEntries>;

    fn exits(effect: P::Effect) -> Self::Exits {
        MountExits {
            own: Some(effect),
            inner: None,
        }
    }

    fn empty_exits() -> Self::Exits {
        MountExits {
            own: None,
            inner: None,
        }
    }

    fn own_effect(exits: &Self::Exits) -> Option<&P::Effect> {
        exits.own.as_ref()
    }

    fn clear_own_effect(exits: &mut Self::Exits) {
        exits.own = None;
    }

    fn has_due_exit(exits: &Self::Exits, progress: ExitProgress) -> bool {
        let inner_is_due = match &exits.inner {
            Some(inner) => <Self as MountList<P>>::inner_is_due(
                inner,
                ExitProgress {
                    outermost: progress.outermost && exits.own.is_none(),
                    ..progress
                },
            ),
            None => false,
        };

        inner_is_due || (exits.own.is_some() && progress.own_effect_is_due())
    }

    fn is_spent(exits: &Self::Exits) -> bool {
        exits.own.is_none()
            && match &exits.inner {
                Some(inner) => <Self as MountList<P>>::inner_is_spent(inner),
                None => true,
            }
    }

    fn no_entries() -> Self::Entries {
        None
    }

    fn has_no_entries(entries: &Self::Entries) -> bool {
        entries.is_none()
    }

    fn merge_entries(entries: &mut Self::Entries, added: Self::Entries) {
        match entries.as_mut() {
            None => *entries = added,
            Some(current) => {
                if let Some(added) = added {
                    <Self as MountList<P>>::merge_inner_entries(current, added);
                }
            }
        }
    }

    fn entry_step(
        entries: &Self::Entries,
        depth: usize,
        vertex_depth: usize,
        leaf_depth: usize,
    ) -> EntryStep {
        entries
            .as_ref()
            .and_then(|inner| {
                <Self as MountList<P>>::inner_entry_step(inner, depth, vertex_depth, leaf_depth)
            })
            .unwrap_or_else(|| <() as Mounts<P>>::entry_step(&(), depth, vertex_depth, leaf_depth))
    }
}

// MARK: Mount Operations

/// The operations of a mount that do not depend on the mode of either machine.
///
/// The trait is implemented for every [`Mount`]. The operations that build or
/// route records require the mount set of `P` to be a [`MountList`] in which
/// the mount sits at its [`Position`](Mount::Position), so that the operations
/// without records stay usable for a parent whose mount set is not a list.
pub trait MountOps<P: Submachine>: Mount<P> + Sized {
    /// Return the target that enters the mounted machine through its initial
    /// transition.
    ///
    /// The target names the mount node and ends in the leaf of the mounted
    /// machine's initial target.
    fn initial_target() -> StateTarget<P> {
        composite_target::<P>(
            Self::wrap_state(StateTarget::into_leaf(<Self::Child as Machine>::initial())),
            Self::DEPTH,
        )
    }

    /// Return the target that enters the mounted machine through `entry_point`.
    ///
    /// The target names the mount node and carries the effect of the entry
    /// point and the vertex of the target that the mounted machine's entry
    /// point handler returns.
    fn entry_point_target(entry_point: <Self::Child as Submachine>::EntryPoint) -> StateTarget<P>
    where
        P::Mounts: MountList<P>,
        Self::Position: Route<P, Self, P::Mounts>,
    {
        let (target, effect) = <Self::Child as Submachine>::__enter(entry_point);
        let (leaf, vertex, inner) = target.into_parts();
        let entry = MountEntry {
            effect: Some(effect),
            vertex: EntryVertex::Named(vertex),
            inner,
        };

        entry_target::<P>(
            Self::wrap_state(leaf),
            Self::DEPTH,
            <P::Mounts as MountList<P>>::wrap_entries(<Self::Position as Route<
                P,
                Self,
                P::Mounts,
            >>::inner_entries(entry)),
        )
    }

    /// Return the entry effects that entering `node` through its initial
    /// transition carries.
    ///
    /// The mount node carries the entries of the mounted machine's initial
    /// target, and a superstate of the mounted machine carries the entries of
    /// its own initial target. The record is empty if the mounted machine
    /// carries none.
    fn initial_entries(
        node: &SubmachineNode<SubmachineSuperstate<'_, Self::Child>>,
    ) -> <P::Mounts as Mounts<P>>::Entries
    where
        P::Mounts: MountList<P>,
        Self::Position: Route<P, Self, P::Mounts>,
    {
        let child_entries = match node {
            SubmachineNode::Mount => {
                let (_leaf, _vertex, entries) = <Self::Child as Machine>::initial().into_parts();

                entries
            }
            SubmachineNode::Inner(superstate) => {
                <Self::Child as Submachine>::__superstate_initial_entries(superstate)
            }
        };

        lift_entries::<Self::Child, P>(child_entries, |inner| {
            <P::Mounts as MountList<P>>::wrap_entries(<Self::Position as Route<
                P,
                Self,
                P::Mounts,
            >>::inner_entries(MountEntry {
                effect: None,
                vertex: EntryVertex::Inherit,
                inner,
            }))
        })
    }
}

impl<P: Submachine, B: Mount<P>> MountOps<P> for B {}

#[cfg(test)]
mod fixtures;

#[cfg(test)]
mod tests {
    use super::fixtures::{
        Frame, FrameMountLeft, FrameMountRight, FrameState, Latch, LatchDone, LatchEntry,
        LatchState, PinState,
    };
    use super::*;
    use crate::outcome::Vertex;
    use crate::private::{NodeOutcome, TransitionKind};

    type FrameMounts = (FrameMountLeft, (FrameMountRight, ()));

    type FrameExits = <FrameMounts as Mounts<Frame>>::Exits;

    type FrameEntries = <FrameMounts as Mounts<Frame>>::Entries;

    #[test]
    fn route_injects_by_position() {
        let left = <First as Route<Frame, FrameMountLeft, FrameMounts>>::inner_exits(MountExits {
            own: Some(1),
            inner: None,
        });
        let right =
            <Next<First> as Route<Frame, FrameMountRight, FrameMounts>>::inner_exits(MountExits {
                own: Some(1),
                inner: None,
            });

        assert_eq!(
            left,
            RecordSum::Here(MountExits {
                own: Some(1),
                inner: None
            })
        );
        assert_eq!(
            right,
            RecordSum::There(RecordSum::Here(MountExits {
                own: Some(1),
                inner: None
            }))
        );
    }

    /// The record of `Frame` that holds an effect of the right `Latch`, which
    /// in turn holds `grandchild` for its `Pin`.
    fn nested_exits(grandchild: Option<u8>) -> FrameExits {
        MountExits {
            own: None,
            inner: Some(RecordSum::There(RecordSum::Here(MountExits {
                own: Some(16),
                inner: Some(RecordSum::Here(grandchild)),
            }))),
        }
    }

    #[test]
    fn nested_exit_is_due_by_progress() {
        let progress = |active_depth| ExitProgress {
            active_depth,
            boundary_depth: 0,
            outermost: true,
        };
        let full = nested_exits(Some(8));
        let without_grandchild = nested_exits(None);

        assert!(!<FrameMounts as Mounts<Frame>>::has_due_exit(
            &full,
            progress(4)
        ));
        assert!(<FrameMounts as Mounts<Frame>>::has_due_exit(
            &full,
            progress(3)
        ));
        assert!(!<FrameMounts as Mounts<Frame>>::has_due_exit(
            &without_grandchild,
            progress(3)
        ));
        assert!(<FrameMounts as Mounts<Frame>>::has_due_exit(
            &without_grandchild,
            progress(2)
        ));
    }

    #[test]
    fn nested_exit_follows_the_boundary_of_the_outermost_effect() {
        let progress = |active_depth, boundary_depth, outermost| ExitProgress {
            active_depth,
            boundary_depth,
            outermost,
        };
        let record = nested_exits(None);

        // The right mount node is not active yet, so nothing of it is due.
        assert!(!<FrameMounts as Mounts<Frame>>::has_due_exit(
            &record,
            progress(1, 0, true)
        ));

        // The effect of the right `Latch` is the outermost one and is due once
        // its level is the deepest one that stays active.
        assert!(<FrameMounts as Mounts<Frame>>::has_due_exit(
            &record,
            progress(3, 3, true)
        ));

        // An effect of an enclosing transition is outermost instead, so it
        // is not due before the `Latch` is exited entirely.
        assert!(!<FrameMounts as Mounts<Frame>>::has_due_exit(
            &record,
            progress(3, 3, false)
        ));
    }

    #[test]
    fn nested_record_is_spent() {
        let spent = MountExits {
            own: None,
            inner: Some(RecordSum::There(RecordSum::Here(MountExits {
                own: None,
                inner: Some(RecordSum::Here(None)),
            }))),
        };

        assert!(!<FrameMounts as Mounts<Frame>>::is_spent(&nested_exits(
            Some(8)
        )));
        assert!(<FrameMounts as Mounts<Frame>>::is_spent(&spent));
        assert!(<FrameMounts as Mounts<Frame>>::is_spent(
            &<FrameMounts as Mounts<Frame>>::empty_exits()
        ));
        assert!(!<FrameMounts as Mounts<Frame>>::is_spent(
            &<FrameMounts as Mounts<Frame>>::exits(32)
        ));
    }

    /// The entry record of `Frame` that carries `outer` for the right `Latch`
    /// and `inner` for the `Pin` below it, and that names `vertex` in the
    /// right `Latch`.
    fn nested_entries(outer: Option<u16>, inner: Option<u8>, vertex: Vertex) -> FrameEntries {
        Some(RecordSum::There(RecordSum::Here(MountEntry {
            effect: outer,
            vertex: EntryVertex::Named(vertex),
            inner: Some(RecordSum::Here(MountEntry {
                effect: inner,
                vertex: EntryVertex::Inherit,
                inner: (),
            })),
        })))
    }

    #[test]
    fn nested_entry_steps() {
        let step = |entries: &FrameEntries, depth| {
            <FrameMounts as Mounts<Frame>>::entry_step(entries, depth, 2, 4)
        };
        let vertex = Vertex::Composite { depth: 1 };
        let carried = nested_entries(Some(5), Some(3), vertex);
        let initial = nested_entries(None, None, vertex);

        assert_eq!(step(&carried, 1), EntryStep::Nothing);
        assert_eq!(step(&carried, 2), EntryStep::EntryEffect);
        assert_eq!(step(&carried, 3), EntryStep::EntryEffect);
        assert_eq!(step(&initial, 2), EntryStep::InitialEffect);
        assert_eq!(step(&initial, 3), EntryStep::InitialEffect);
        assert_eq!(step(&None, 2), EntryStep::InitialEffect);

        // An effect of the mount node does not run at a level below it.
        assert_eq!(
            step(&nested_entries(Some(5), None, vertex), 3),
            EntryStep::InitialEffect
        );

        // The vertex that the entry names inside the mounted machine applies
        // instead of the vertex of the whole target.
        assert_eq!(
            step(
                &nested_entries(None, None, Vertex::Composite { depth: 2 }),
                3
            ),
            EntryStep::Nothing
        );
    }

    #[test]
    fn entries_merge_per_mount() {
        let right = |effect, vertex, inner| {
            Some(RecordSum::There(RecordSum::Here(MountEntry {
                effect,
                vertex,
                inner,
            })))
        };
        let added: FrameEntries = right(
            None,
            EntryVertex::Inherit,
            Some(RecordSum::Here(MountEntry {
                effect: Some(3),
                vertex: EntryVertex::Inherit,
                inner: (),
            })),
        );

        // Both records hold the right mount: the inner records merge and the
        // current effect and vertex stay.
        let mut current: FrameEntries = right(Some(5), EntryVertex::Named(Vertex::Leaf), None);

        <FrameMounts as Mounts<Frame>>::merge_entries(&mut current, added);

        assert_eq!(
            current,
            right(
                Some(5),
                EntryVertex::Named(Vertex::Leaf),
                Some(RecordSum::Here(MountEntry {
                    effect: Some(3),
                    vertex: EntryVertex::Inherit,
                    inner: (),
                }))
            )
        );

        // The records hold different mounts: nothing merges.
        let left: FrameEntries = Some(RecordSum::Here(MountEntry {
            effect: Some(9),
            vertex: EntryVertex::Inherit,
            inner: None,
        }));
        let mut current = left;
        let added: FrameEntries = right(
            None,
            EntryVertex::Inherit,
            Some(RecordSum::Here(MountEntry {
                effect: Some(3),
                vertex: EntryVertex::Inherit,
                inner: (),
            })),
        );

        <FrameMounts as Mounts<Frame>>::merge_entries(&mut current, added);

        assert_eq!(current, left);

        // An empty record takes the added one.
        let mut current: FrameEntries = None;

        <FrameMounts as Mounts<Frame>>::merge_entries(&mut current, added);

        assert_eq!(current, added);
    }

    /// The record of `Frame` that holds `own` of the right `Latch`.
    fn right_exits(own: u16) -> FrameExits {
        MountExits {
            own: None,
            inner: Some(RecordSum::There(RecordSum::Here(MountExits {
                own: Some(own),
                inner: None,
            }))),
        }
    }

    #[test]
    fn lift_every_variant() {
        let lift = |outcome: NodeOutcome<Latch>| outcome.lift::<Frame, FrameMountRight>();
        let held = || LatchState::Held(PinState::Idle);
        let right = || FrameState::Right(held());
        let latch_exits = || MountExits {
            own: Some(16),
            inner: None,
        };

        assert_eq!(lift(NodeOutcome::Handled), Ok(NodeOutcome::Handled));
        assert_eq!(lift(NodeOutcome::Super), Ok(NodeOutcome::Super));
        assert_eq!(
            lift(NodeOutcome::DeferToMount { mount_offset: 3 }),
            Ok(NodeOutcome::DeferToMount { mount_offset: 3 })
        );
        assert_eq!(
            lift(NodeOutcome::Transition {
                target: StateTarget::new(held()),
                kind: TransitionKind::External,
                handler_offset: 1,
                exits: latch_exits(),
            }),
            Ok(NodeOutcome::Transition {
                target: StateTarget::new(right()),
                kind: TransitionKind::External,
                handler_offset: 1,
                exits: right_exits(16),
            })
        );
        assert_eq!(
            lift(NodeOutcome::Transition {
                target: composite_target::<Latch>(held(), 1),
                kind: TransitionKind::External,
                handler_offset: 1,
                exits: latch_exits(),
            }),
            Ok(NodeOutcome::Transition {
                target: composite_target::<Frame>(right(), 3),
                kind: TransitionKind::External,
                handler_offset: 1,
                exits: right_exits(16),
            })
        );
        assert_eq!(
            lift(NodeOutcome::Terminate {
                exits: latch_exits(),
                handler_offset: Some(1),
            }),
            Ok(NodeOutcome::Terminate {
                exits: right_exits(16),
                handler_offset: Some(1),
            })
        );
        assert_eq!(
            lift(NodeOutcome::ExitPoint(
                LatchDone::Released,
                MountExits {
                    own: None,
                    inner: None
                }
            )),
            Err((
                LatchDone::Released,
                MountExits {
                    own: None,
                    inner: None
                }
            ))
        );
    }

    #[test]
    fn lift_wraps_child_entries_as_inherited_entry() {
        let leaf = LatchState::Held(PinState::Idle);
        let entries = Some(RecordSum::Here(MountEntry {
            effect: Some(4u8),
            vertex: EntryVertex::Named(Vertex::Leaf),
            inner: (),
        }));
        let child_target = StateTarget::<Latch>::with_entries(leaf, Vertex::Leaf, entries);

        let lifted = NodeOutcome::Transition {
            target: child_target,
            kind: TransitionKind::Local,
            handler_offset: 0,
            exits: MountExits {
                own: None,
                inner: None,
            },
        }
        .lift::<Frame, FrameMountRight>();

        let expected = StateTarget::<Frame>::with_entries(
            FrameState::Right(LatchState::Held(PinState::Idle)),
            Vertex::Leaf,
            Some(RecordSum::There(RecordSum::Here(MountEntry {
                effect: None,
                vertex: EntryVertex::Inherit,
                inner: Some(RecordSum::Here(MountEntry {
                    effect: Some(4u8),
                    vertex: EntryVertex::Named(Vertex::Leaf),
                    inner: (),
                })),
            }))),
        );

        assert_eq!(
            lifted,
            Ok(NodeOutcome::Transition {
                target: expected,
                kind: TransitionKind::Local,
                handler_offset: 0,
                exits: MountExits {
                    own: None,
                    inner: Some(RecordSum::There(RecordSum::Here(MountExits {
                        own: None,
                        inner: None,
                    }))),
                },
            })
        );
    }

    #[test]
    fn neutral_targets_and_entries() {
        assert_eq!(
            <FrameMountRight as MountOps<Frame>>::initial_target(),
            composite_target::<Frame>(FrameState::Right(LatchState::Held(PinState::Idle)), 2)
        );
        assert_eq!(
            <FrameMountRight as MountOps<Frame>>::initial_entries(&SubmachineNode::Mount),
            None
        );
    }

    #[test]
    fn entry_point_target_carries_the_entry_effect() {
        let target = <FrameMountRight as MountOps<Frame>>::entry_point_target(LatchEntry::Resume);

        assert_eq!(
            target,
            entry_target::<Frame>(
                FrameState::Right(LatchState::Held(PinState::Idle)),
                2,
                Some(RecordSum::There(RecordSum::Here(MountEntry {
                    effect: Some(7),
                    vertex: EntryVertex::Named(Vertex::Composite { depth: 1 }),
                    inner: None,
                })))
            )
        );
    }
}
