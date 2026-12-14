//! The records that carry the effects of a transition.

/// The machines mounted in the machine `M`, as far as the effects of a
/// transition of `M` depend on them.
///
/// A record of type [`Mounts::Exits`] holds the effects of one transition that
/// run while it exits and that have not completed yet. The engine of a machine
/// asks [`has_due_exit`](Mounts::has_due_exit) before each exit action and
/// once after the last one.
///
/// Every implementation keeps one invariant: when `has_due_exit` reports a due
/// effect, the machine's hidden `__run_next_due_exit`, in either mode, runs
/// the innermost due effect and removes it from the record once its handler
/// completed. An engine that calls it while `has_due_exit` holds therefore
/// terminates.
///
/// A record of type [`Mounts::Entries`] holds the entry effects that a target
/// carries and that have not completed yet. The engine of a machine asks
/// [`entry_step`](Mounts::entry_step) after each level it entered. When it
/// answers [`EntryStep::EntryEffect`], the machine's hidden
/// `__run_entry_effect`, in either mode, runs the carried effect of that level
/// and removes it from the record once its handler completed.
///
/// A node that is entered through its initial transition may carry entry
/// effects in its initial target. The engine then merges them into the record
/// with [`merge_entries`](Mounts::merge_entries) right after the node's entry
/// action, so that the levels below find them through `entry_step`.
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a mount set; hand-written machines declare `type Mounts = ();`"
)]
pub trait Mounts<M: crate::Machine> {
    /// The exit-side effects of one transition.
    type Exits;

    /// The entry effects that a target carries.
    type Entries;

    /// Return a record holding `effect` as the machine's own effect.
    fn exits(effect: M::Effect) -> Self::Exits;

    /// Return a record holding no effect.
    fn empty_exits() -> Self::Exits;

    /// Return the machine's own effect in `exits`, if it has not run.
    fn own_effect(exits: &Self::Exits) -> Option<&M::Effect>;

    /// Remove the machine's own effect from `exits`.
    fn clear_own_effect(exits: &mut Self::Exits);

    /// Return whether an effect of `exits` is due at `progress`.
    fn has_due_exit(exits: &Self::Exits, progress: ExitProgress) -> bool;

    /// Return whether `exits` holds no effect that has not run.
    fn is_spent(exits: &Self::Exits) -> bool;

    /// Return a record holding no entry effect.
    fn no_entries() -> Self::Entries;

    /// Return whether `entries` is the record that
    /// [`no_entries`](Mounts::no_entries) returns.
    ///
    /// Such a record carries nothing, so a machine that mounts `M` keeps no
    /// record of it.
    #[doc(hidden)]
    fn has_no_entries(entries: &Self::Entries) -> bool;

    /// Add the entry effects of `added` to `entries`.
    ///
    /// `added` holds the effects that the initial target of a node carries. An
    /// effect that `entries` already holds for the same mount stays as it is,
    /// and only the records of the mounted machines merge.
    ///
    /// The default implementation adds nothing, which suits a mount set whose
    /// initial targets carry no entry effects.
    #[doc(hidden)]
    fn merge_entries(entries: &mut Self::Entries, added: Self::Entries) {
        let _ = (entries, added);
    }

    /// Return what runs after the level at `depth` was entered, before the
    /// level below it is entered.
    ///
    /// The entry ends at a leaf at `leaf_depth`, its target names the node at
    /// `vertex_depth` and carries `entries`. Depths count the levels of `M`,
    /// where a top-level node has depth 1.
    fn entry_step(
        entries: &Self::Entries,
        depth: usize,
        vertex_depth: usize,
        leaf_depth: usize,
    ) -> EntryStep;
}

/// What runs between the entry action of a level and the entry of the level
/// below it.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum EntryStep {
    /// Nothing runs.
    Nothing,
    /// The initial effect of the node runs, because the node is entered
    /// through its initial transition.
    InitialEffect,
    /// The entry effect that the target carries for the node runs.
    EntryEffect,
}

/// How far a transition has exited the levels of a machine.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ExitProgress {
    /// The depth of the deepest active level, counted in the machine that owns
    /// the record.
    pub active_depth: usize,
    /// The depth of the deepest level the transition keeps active, counted the
    /// same way.
    pub boundary_depth: usize,
    /// Whether the machine's own effect is the outermost effect of the
    /// transition.
    pub outermost: bool,
}

impl ExitProgress {
    /// Return whether the machine's own effect is due: the outermost effect
    /// once the active depth reached the boundary, any other once every level
    /// of the machine has been exited.
    pub fn own_effect_is_due(&self) -> bool {
        if self.outermost {
            self.active_depth == self.boundary_depth
        } else {
            self.active_depth == 0
        }
    }
}

/// A machine that mounts no machine records at most its own effect, and its
/// targets carry no entry effect.
impl<M: crate::Machine> Mounts<M> for () {
    type Exits = Option<M::Effect>;
    type Entries = ();

    fn exits(effect: M::Effect) -> Self::Exits {
        Some(effect)
    }

    fn empty_exits() -> Self::Exits {
        None
    }

    fn own_effect(exits: &Self::Exits) -> Option<&M::Effect> {
        exits.as_ref()
    }

    fn clear_own_effect(exits: &mut Self::Exits) {
        *exits = None;
    }

    fn has_due_exit(exits: &Self::Exits, progress: ExitProgress) -> bool {
        <Self as Mounts<M>>::own_effect(exits).is_some() && progress.own_effect_is_due()
    }

    fn is_spent(exits: &Self::Exits) -> bool {
        exits.is_none()
    }

    fn no_entries() -> Self::Entries {}

    fn has_no_entries(_entries: &Self::Entries) -> bool {
        true
    }

    /// A composite node at or below the target's vertex is entered through its
    /// initial transition. The leaf has none.
    fn entry_step(
        _entries: &Self::Entries,
        depth: usize,
        vertex_depth: usize,
        leaf_depth: usize,
    ) -> EntryStep {
        if depth < leaf_depth && depth >= vertex_depth {
            EntryStep::InitialEffect
        } else {
            EntryStep::Nothing
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::StateTarget;

    struct TestMachine;

    impl crate::Machine for TestMachine {
        type State = ();
        type Event = ();
        type Context<'ctx, 'data: 'ctx> = ();
        type ExitPoint = core::convert::Infallible;
        type Effect = u8;
        type Mounts = ();

        fn initial() -> StateTarget<Self> {
            StateTarget::new(())
        }
    }

    #[test]
    fn unit_record_is_spent_without_own_effect() {
        assert!(<() as Mounts<TestMachine>>::is_spent(&None));
        assert!(!<() as Mounts<TestMachine>>::is_spent(&Some(3)));
    }
}
