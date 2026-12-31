//! A hand-written machine that the unit tests of the vocabulary share.
//!
//! The machine uses only public items of the crate. Its hierarchy is:
//!
//! ```plain
//! top region
//!   Idle
//!   Finished (final)
//!   Active (composite, deep history)
//!     Washing
//!     Dryer (submachine)
//!     Cycle (composite)
//!       Rinsing
//! ```

use crate::prelude::{Machine, Target};
use crate::target::Vertex;
use crate::{CompositeNode, HistoryKind, HistoryStore, StateKind, StateNode};

pub(crate) struct Washer;

#[derive(Clone, Eq, PartialEq, Debug)]
pub(crate) enum WasherState {
    Idle,
    Washing { cycles: u8 },
    Dryer,
    Rinsing,
    Finished,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) enum WasherComposite {
    Active,
    Cycle,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) enum WasherChoice {
    Spin,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) enum WasherSubmachineEntry {
    Dryer(Option<u8>),
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) enum WasherExitPoint {
    Drained,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) enum WasherEffect {
    Beep,
    Drain,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) enum WasherError {
    Jammed,
}

#[derive(Default)]
pub(crate) struct WasherHistory {
    active: Option<WasherState>,
}

impl Machine for Washer {
    type State = WasherState;
    type CompositeState = WasherComposite;
    type Choice = WasherChoice;
    type SubmachineEntry = WasherSubmachineEntry;
    type History = WasherHistory;
    type Event = ();
    type Context<'ctx, 'data: 'ctx> = ();
    type Effect = WasherEffect;
    type Error = WasherError;
    type EntryPoint = ();
    type ExitPoint = WasherExitPoint;

    fn initial() -> Target<Self> {
        Target::state(WasherState::Idle)
    }

    fn entry_point(_entry_point: ()) -> Target<Self> {
        Self::initial()
    }

    fn choice_parent(choice: &WasherChoice) -> Option<WasherComposite> {
        match choice {
            WasherChoice::Spin => Some(WasherComposite::Active),
        }
    }
}

impl StateNode<Washer> for WasherState {
    fn parent(&self) -> Option<WasherComposite> {
        match self {
            Self::Idle | Self::Finished => None,
            Self::Washing { .. } | Self::Dryer => Some(WasherComposite::Active),
            Self::Rinsing => Some(WasherComposite::Cycle),
        }
    }

    fn kind(&self) -> StateKind {
        match self {
            Self::Idle | Self::Washing { .. } | Self::Rinsing => StateKind::Simple,
            Self::Dryer => StateKind::Submachine,
            Self::Finished => StateKind::Final,
        }
    }
}

impl CompositeNode<Washer> for WasherComposite {
    fn parent(self) -> Option<Self> {
        match self {
            Self::Active => None,
            Self::Cycle => Some(Self::Active),
        }
    }

    fn initial(self) -> Target<Washer> {
        match self {
            Self::Active => Target::state(WasherState::Washing { cycles: 0 }),
            Self::Cycle => Target::state(WasherState::Rinsing),
        }
    }

    fn history(self) -> Option<HistoryKind> {
        match self {
            Self::Active => Some(HistoryKind::Deep),
            Self::Cycle => None,
        }
    }

    fn history_default(self) -> Option<Target<Washer>> {
        match self {
            Self::Active => Some(Target::state(WasherState::Dryer)),
            Self::Cycle => None,
        }
    }
}

impl HistoryStore<Washer> for WasherHistory {
    fn record(&mut self, composite: WasherComposite, state: &WasherState) {
        if composite == WasherComposite::Active {
            self.active = Some(state.clone());
        }
    }

    fn get(&self, composite: WasherComposite) -> Option<&WasherState> {
        match composite {
            WasherComposite::Active => self.active.as_ref(),
            WasherComposite::Cycle => None,
        }
    }

    fn copy(&self, composite: WasherComposite) -> Option<WasherState> {
        match composite {
            WasherComposite::Active => self.active.clone(),
            WasherComposite::Cycle => None,
        }
    }

    fn take(&mut self, composite: WasherComposite) -> Option<WasherState> {
        match composite {
            WasherComposite::Active => self.active.take(),
            WasherComposite::Cycle => None,
        }
    }
}

/// A comparable copy of the vertex that a target of [`Washer`] names.
#[derive(Eq, PartialEq, Debug)]
pub(crate) enum Resolved {
    State(WasherState),
    Composite(WasherComposite),
    History(WasherComposite),
    Choice(WasherChoice),
    Submachine(WasherSubmachineEntry),
    Exit(WasherExitPoint),
    Terminate,
}

pub(crate) fn resolve(target: &Target<Washer>) -> Resolved {
    match target.vertex() {
        Vertex::State(state) => Resolved::State(state.clone()),
        Vertex::Composite(composite) => Resolved::Composite(*composite),
        Vertex::History(composite) => Resolved::History(*composite),
        Vertex::Choice(choice) => Resolved::Choice(*choice),
        Vertex::Submachine(entry) => Resolved::Submachine(*entry),
        Vertex::Exit(exit_point) => Resolved::Exit(*exit_point),
        Vertex::Terminate => Resolved::Terminate,
    }
}

// The test build links `std`, so the compiler does not prove that the crate is
// `no_std`. The check reads the crate root as text. The embedded builds prove
// the property for the library itself.
#[test]
fn crate_root_declares_no_std_and_links_std_only_for_tests() {
    let root = include_str!("lib.rs");

    assert!(root.contains("\n#![no_std]\n"));
    assert!(root.contains("\n#[cfg(test)]\nextern crate std;\n"));
    assert!(!root.contains("extern crate alloc"));
}
