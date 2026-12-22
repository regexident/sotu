//! The reasons why the model cannot execute a description.

use core::fmt;

use super::description::Name;

/// A reason why the model cannot execute a description.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Inconsistency {
    DuplicateName(Name),
    UnknownVertex {
        user: Name,
        name: Name,
    },
    ParentNotComposite {
        vertex: Name,
        parent: Name,
    },
    ParentCycle(Name),
    MissingInitial(Name),
    InitialOutsideComposite(Name),
    InitialTargetOutside {
        composite: Name,
        target: Name,
    },
    DataOutsideSimpleState(Name),
    HistoryOutsideComposite(Name),
    DefaultHistoryOutside {
        composite: Name,
        target: Name,
    },
    HistoryTargetWithoutHistory {
        user: Name,
        composite: Name,
    },
    FinalStateWithBehavior(Name),
    ChoiceWithBehavior(Name),
    ChoiceWithoutBranches(Name),
    ChoiceWithoutDefault(Name),
    BranchesOutsideChoice(Name),
    BumpWithoutEffect(Name),
    ChildMismatch(Name),
    ExitPointInChild(Name),
    DuplicateEntryPoint(Name),
    EntryPointToExitPoint(Name),
    UnknownEntryPoint {
        user: Name,
        state: Name,
        entry_point: Name,
    },
    EntryPointOutsideSubmachine {
        user: Name,
        vertex: Name,
    },
    RepliesOutsideSubmachine(Name),
    UnknownExitPoint {
        state: Name,
        exit_point: Name,
    },
    UnmappedExitPoint {
        state: Name,
        exit_point: Name,
    },
    RepeatedExitPoint {
        state: Name,
        exit_point: Name,
    },
    IllFormedCompletion(Name),
    IllFormedLocalTransition(Name),
    TargetData {
        user: Name,
        vertex: Name,
        expected: bool,
    },
}

impl fmt::Display for Inconsistency {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateName(name) => write!(formatter, "two vertices have the name `{name}`"),
            Self::UnknownVertex { user, name } => write!(
                formatter,
                "{user} names the vertex `{name}`, which does not exist"
            ),
            Self::ParentNotComposite { vertex, parent } => write!(
                formatter,
                "the parent `{parent}` of `{vertex}` is not a composite state"
            ),
            Self::ParentCycle(name) => write!(formatter, "the parents of `{name}` form a cycle"),
            Self::MissingInitial(name) => write!(
                formatter,
                "the composite state `{name}` has no initial transition"
            ),
            Self::InitialOutsideComposite(name) => write!(
                formatter,
                "`{name}` has an initial transition and is not a composite state"
            ),
            Self::InitialTargetOutside { composite, target } => write!(
                formatter,
                "the initial transition of `{composite}` goes to `{target}`, which is not inside it"
            ),
            Self::DataOutsideSimpleState(name) => {
                write!(formatter, "`{name}` holds data and is not a simple state")
            }
            Self::HistoryOutsideComposite(name) => {
                write!(
                    formatter,
                    "`{name}` has history and is not a composite state"
                )
            }
            Self::DefaultHistoryOutside { composite, target } => write!(
                formatter,
                "the default history target of `{composite}` is `{target}`, which is not inside it"
            ),
            Self::HistoryTargetWithoutHistory { user, composite } => write!(
                formatter,
                "{user} names the history of `{composite}`, which has no history"
            ),
            Self::FinalStateWithBehavior(name) => write!(
                formatter,
                "the final state `{name}` has a behavior, a handler or data"
            ),
            Self::ChoiceWithBehavior(name) => write!(
                formatter,
                "the choice `{name}` has a behavior, a handler, a completion function or data"
            ),
            Self::ChoiceWithoutBranches(name) => {
                write!(formatter, "the choice `{name}` has no branch")
            }
            Self::ChoiceWithoutDefault(name) => write!(
                formatter,
                "the last branch of the choice `{name}` does not apply in every case"
            ),
            Self::BranchesOutsideChoice(name) => {
                write!(formatter, "`{name}` has branches and is not a choice")
            }
            Self::BumpWithoutEffect(name) => write!(
                formatter,
                "a rule of `{name}` bumps data that does not exist or answers `Unhandled`"
            ),
            Self::ChildMismatch(name) => write!(
                formatter,
                "`{name}` is a submachine state without a child, or it has a child and is no submachine state"
            ),
            Self::ExitPointInChild(name) => write!(
                formatter,
                "the entry of the child of the submachine state `{name}`, or a recovery inside the child, can end at an exit point"
            ),
            Self::RepliesOutsideSubmachine(name) => write!(
                formatter,
                "`{name}` has a continuation and is not a submachine state"
            ),
            Self::UnknownExitPoint { state, exit_point } => write!(
                formatter,
                "the continuation of `{state}` maps the exit point `{exit_point}`, which its child does not have"
            ),
            Self::UnmappedExitPoint { state, exit_point } => write!(
                formatter,
                "the continuation of `{state}` does not map the exit point `{exit_point}` of its child"
            ),
            Self::RepeatedExitPoint { state, exit_point } => write!(
                formatter,
                "the continuation of `{state}` maps the exit point `{exit_point}` of its child twice"
            ),
            Self::DuplicateEntryPoint(name) => {
                write!(formatter, "two entry points have the name `{name}`")
            }
            Self::EntryPointToExitPoint(name) => {
                write!(formatter, "the entry point `{name}` goes to an exit point")
            }
            Self::UnknownEntryPoint {
                user,
                state,
                entry_point,
            } => write!(
                formatter,
                "{user} enters `{state}` through the entry point `{entry_point}`, which its child does not have"
            ),
            Self::EntryPointOutsideSubmachine { user, vertex } => write!(
                formatter,
                "{user} names an entry point for {vertex}, which is no submachine state"
            ),
            Self::IllFormedCompletion(name) => write!(
                formatter,
                "the completion function of `{name}` gives an answer other than `Unhandled` or `Transition`"
            ),
            Self::IllFormedLocalTransition(name) => write!(
                formatter,
                "`{name}` answers a local transition, and it is not a composite state with a target that it properly contains"
            ),
            Self::TargetData {
                user,
                vertex,
                expected,
            } => write!(
                formatter,
                "a target of {user} {} data for `{vertex}`",
                if *expected { "gives no" } else { "gives" }
            ),
        }
    }
}
