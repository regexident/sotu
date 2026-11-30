//! The records that carry the exit-side effects of a transition.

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
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a mount set; hand-written machines declare `type Mounts = ();`"
)]
pub trait Mounts<M: crate::Machine> {
    /// The exit-side effects of one transition.
    type Exits;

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

/// A machine that mounts no machine records at most its own effect.
impl<M: crate::Machine> Mounts<M> for () {
    type Exits = Option<M::Effect>;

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
}
