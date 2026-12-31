use core::fmt;

use crate::Machine;

/// The vertex that a [`Target`] names.
///
/// The enum is private to the crate, so that its layout can change without a
/// change of the public interface.
pub(crate) enum Vertex<M: Machine> {
    /// A simple, final or submachine state, with the data the target carries.
    State(M::State),
    /// A composite state, entered by default.
    Composite(M::CompositeState),
    /// A composite state, entered at its recorded history.
    History(M::CompositeState),
    /// A choice pseudostate.
    Choice(M::Choice),
    /// A submachine state, with the entry point to enter it through.
    Submachine(M::SubmachineEntry),
    /// An exit point of the machine.
    Exit(M::ExitPoint),
    /// The terminate pseudostate.
    Terminate,
}

// uml[impl sm.meta.transition-vertex-containment]
/// The end of a transition: a vertex of the machine and an optional effect.
///
/// A target is the value that a handler, an initial transition or a choice
/// function gives to name where a transition goes. The functions of this
/// type build the target for each kind of vertex. The effect of the
/// transition is a value of the type [`Machine::Effect`]. It is attached with
/// [`Target::with`], and the machine runs it at the point where UML runs the
/// effect of a transition.
///
/// A [`Machine::State`] does not convert into a target through a `From`
/// implementation of this crate. The compiler rejects such an implementation
/// for a generic machine. Use [`Target::state`], or the `From`
/// implementations that the `sotu` macros generate for each machine.
pub struct Target<M: Machine> {
    vertex: Vertex<M>,
    effect: Option<M::Effect>,
}

impl<M: Machine> Target<M> {
    /// Returns the crate-internal vertex that this target names.
    pub(crate) fn vertex(&self) -> &Vertex<M> {
        &self.vertex
    }

    /// Returns the effect that this target carries, if it has one.
    pub(crate) fn effect(&self) -> Option<&M::Effect> {
        self.effect.as_ref()
    }

    /// Splits this target into the vertex that it names and its effect.
    pub(crate) fn into_parts(self) -> (Vertex<M>, Option<M::Effect>) {
        (self.vertex, self.effect)
    }

    fn from_vertex(vertex: Vertex<M>) -> Self {
        Self {
            vertex,
            effect: None,
        }
    }

    /// Returns a target that enters the state `state`.
    ///
    /// The data of `state` becomes the data of the state while it is active.
    /// If `state` is a submachine state, the target enters its submachine by
    /// default and ignores the configuration of the submachine in `state`.
    ///
    /// This is an associated function, which means that it is called as
    /// `Target::state(state)` instead of `value.state()`.
    pub fn state(state: M::State) -> Self {
        Self::from_vertex(Vertex::State(state))
    }

    /// Returns a target that enters the composite state `composite` by default.
    ///
    /// The machine runs the entry behavior of `composite` and then its
    /// initial transition.
    ///
    /// This is an associated function, which means that it is called as
    /// `Target::composite(composite)` instead of `value.composite()`.
    pub fn composite(composite: M::CompositeState) -> Self {
        Self::from_vertex(Vertex::Composite(composite))
    }

    /// Returns a target that enters the composite state `composite` at its
    /// history.
    ///
    /// The machine restores the leaf that the last record of `composite` holds.
    /// A step records `composite` when it exits `composite`, when its entry can
    /// end at an exit point or reach a choice while `composite` contains the
    /// leaf, and when it goes to the history of `composite` while `composite`
    /// stays active. A restore does not change the record.
    ///
    /// The record is therefore not always the state that was active most
    /// recently. A failure that abandons `composite` runs no exit behavior and
    /// records nothing, so the restore then gives an older leaf.
    ///
    /// If `composite` has no history, the target is a logic error. A debug build
    /// asserts this, and a release build enters `composite` by default. The
    /// [module documentation](crate::blocking) of the engine describes the
    /// entry for each kind of history.
    ///
    /// This is an associated function, which means that it is called as
    /// `Target::history(composite)` instead of `value.history()`.
    pub fn history(composite: M::CompositeState) -> Self {
        Self::from_vertex(Vertex::History(composite))
    }

    /// Returns a target that goes to the choice `choice`.
    ///
    /// The machine calls the choice function of `choice`, and the target that
    /// the function returns is the next part of the transition.
    ///
    /// This is an associated function, which means that it is called as
    /// `Target::choice(choice)` instead of `value.choice()`.
    pub fn choice(choice: M::Choice) -> Self {
        Self::from_vertex(Vertex::Choice(choice))
    }

    /// Returns a target that enters a submachine state through `entry`.
    ///
    /// The machine enters the composite states that contain the submachine
    /// state, runs its entry behavior, and then enters the child. If `entry`
    /// names an entry point of the child, the child enters through it. The
    /// child runs the effect of the target that its function
    /// [`Machine::entry_point`] returns, and then enters down to that target.
    /// Otherwise the child enters by default.
    ///
    /// This is an associated function, which means that it is called as
    /// `Target::submachine(entry)` instead of `value.submachine()`.
    pub fn submachine(entry: M::SubmachineEntry) -> Self {
        Self::from_vertex(Vertex::Submachine(entry))
    }

    /// Returns a target that leaves the machine through the exit point
    /// `exit_point`.
    ///
    /// A root machine exits every active state and terminates with
    /// [`Termination::Exited`](crate::Termination::Exited). A submachine hands
    /// the exit point to its parent.
    ///
    /// This is an associated function, which means that it is called as
    /// `Target::exit(exit_point)` instead of `value.exit()`.
    pub fn exit(exit_point: M::ExitPoint) -> Self {
        Self::from_vertex(Vertex::Exit(exit_point))
    }

    /// Returns a target that terminates the root machine.
    ///
    /// The machine runs the effect of the transition and terminates with
    /// [`Termination::Terminated`](crate::Termination::Terminated). The
    /// transition runs no exit behavior at any level. The exception is the
    /// continuation of a submachine state that maps an exit point of its child
    /// to this target. The child and the submachine state then exit first, and
    /// no other state exits.
    ///
    /// This is an associated function, which means that it is called as
    /// `Target::terminate()` instead of `value.terminate()`.
    pub fn terminate() -> Self {
        Self::from_vertex(Vertex::Terminate)
    }

    /// Returns this target with `effect` as the effect of its transition.
    ///
    /// The vertex of the target does not change. If the target already has an
    /// effect, `effect` replaces it.
    pub fn with(self, effect: M::Effect) -> Self {
        Self {
            effect: Some(effect),
            ..self
        }
    }
}

impl<M: Machine> fmt::Debug for Vertex<M>
where
    M::State: fmt::Debug,
    M::CompositeState: fmt::Debug,
    M::Choice: fmt::Debug,
    M::SubmachineEntry: fmt::Debug,
    M::ExitPoint: fmt::Debug,
{
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::State(state) => formatter.debug_tuple("State").field(state).finish(),
            Self::Composite(composite) => {
                formatter.debug_tuple("Composite").field(composite).finish()
            }
            Self::History(composite) => formatter.debug_tuple("History").field(composite).finish(),
            Self::Choice(choice) => formatter.debug_tuple("Choice").field(choice).finish(),
            Self::Submachine(entry) => formatter.debug_tuple("Submachine").field(entry).finish(),
            Self::Exit(exit_point) => formatter.debug_tuple("Exit").field(exit_point).finish(),
            Self::Terminate => formatter.write_str("Terminate"),
        }
    }
}

impl<M: Machine> fmt::Debug for Target<M>
where
    M::State: fmt::Debug,
    M::CompositeState: fmt::Debug,
    M::Choice: fmt::Debug,
    M::SubmachineEntry: fmt::Debug,
    M::ExitPoint: fmt::Debug,
    M::Effect: fmt::Debug,
{
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Target")
            .field("vertex", self.vertex())
            .field("effect", &self.effect())
            .finish()
    }
}

#[cfg(test)]
mod tests;
