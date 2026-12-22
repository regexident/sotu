//! The `composition` fixture: a parent machine with three submachine states
//! that run two child types.
//!
//! ```plain
//! Parent                                 Gadget (child, recovers)
//!   Idle                                   Region (shallow history)
//!   Group (shallow history)                  Leaf (data)
//!     Held                                   Side
//!     Alpha: submachine state of Gadget      Sealed (final)
//!   Beta: submachine state of Gadget       Rest
//!   Gamma: submachine state of Mini        Finished (final)
//!                                        Mini (child, no recovery)
//!                                          Bit
//!                                          Bite
//!                                          Byte
//!                                          Over (final)
//! ```
//!
//! `Alpha` and `Beta` run two instances of `Gadget`. Each instance has its own
//! data and its own history. `Gamma` runs a `Mini`. Every state except the
//! final states has an entry and an exit behavior, and a submachine state has
//! them too.
//!
//! The parent answers the kinds below `GADGET`, a `Gadget` answers the kinds
//! from `GADGET` to `MINI`, and a `Mini` answers the kinds from `MINI` on. The
//! event map of a submachine state passes an event to the child only if the
//! kind of the event is one of the kinds of the child. The handler of a
//! submachine state and the handler of `Group` answer the events that the
//! child does not handle. Some of these events have the kind of the child, so a
//! test sees the order of the offers: the child first, then the handler of the
//! submachine state, then `Group`.
//!
//! `Gadget` recovers from a failure of a transition that it selected itself.
//! `Mini` has no recovery function, so such a failure reaches the parent. The
//! parent exists with and without a recovery function. A child that reaches a
//! final state completes its submachine state, and the completion function of
//! the submachine state decides the next step. A transition to terminate in a
//! child ends the root machine.
//!
//! A `Gadget` and a `Mini` have entry points. The events `VIA_ALPHA`,
//! `VIA_BETA` and `VIA_GAMMA` enter the child through the entry point that the
//! guard bits `GUARD_C` and `GUARD_D` select. A `Gadget` has the exit points
//! `Done`, `Failed` and `Picked`, and a `Mini` has the exit point `Bye`. The
//! continuation of each submachine state maps each exit point of its child to
//! one target of the parent. A target that depends on the guard bits of the
//! event is a choice of the parent, which runs after the child and the
//! submachine state exited. The continuation of `Alpha` maps `Failed` to
//! terminate. The choices of the parent for `Alpha` can target the history of
//! `Group`, which contains `Alpha`.
//!
//! The handlers and the completion functions choose their answer from the kind
//! and the guard bits of the event. The cases of the guard bits are in
//! "description.rs".

mod awaitable_gadget;
mod awaitable_generated;
mod awaitable_mini;
pub mod description;
mod gadget;
mod generated;
mod mini;

pub(crate) use awaitable_generated::plain::Parent as AwaitableGenerated;
pub(crate) use awaitable_generated::recovering::Parent as AwaitableGeneratedRecovering;
pub(crate) use generated::plain::Parent as Generated;
pub(crate) use generated::recovering::Parent as GeneratedRecovering;

use std::ops::Range;

use sotu::SubEvent;

use crate::harness::{GUARD_C, GUARD_D, Input};
use crate::model::Name;

// MARK: Vocabulary

/// The effects of the transitions of the three machines.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Effect {
    Start,
    GroupInitial,
    GadgetStart,
    RegionInitial,
    MiniStart,
    Taken,
    Left,
    Completed,
    Recovered,
    Entered,
    Quit,
    Bailed,
    Picked,
    Continued,
}

impl Effect {
    /// Returns the name that the description and the trace give the effect.
    pub fn name(self) -> Name {
        match self {
            Self::Start => "Start",
            Self::GroupInitial => "GroupInitial",
            Self::GadgetStart => "GadgetStart",
            Self::RegionInitial => "RegionInitial",
            Self::MiniStart => "MiniStart",
            Self::Taken => "Taken",
            Self::Left => "Left",
            Self::Completed => "Completed",
            Self::Recovered => "Recovered",
            Self::Entered => "Entered",
            Self::Quit => "Quit",
            Self::Bailed => "Bailed",
            Self::Picked => "Picked",
            Self::Continued => "Continued",
        }
    }
}

// MARK: Exit points

/// The exit points of a `Gadget`. A continuation of the parent maps each of
/// them to a target.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum GadgetExit {
    /// The child finished its work.
    Done,
    /// The child gave up.
    Failed,
    /// A choice of the child selected the exit.
    Picked,
}

/// The exit point of a `Mini`.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum MiniExit {
    /// The child leaves.
    Bye,
}

// MARK: Entry points

/// The entry points of a `Gadget`. The parent enters the child through one of
/// them in place of its initial transition.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum GadgetEntry {
    /// The initial transition of the child.
    Initial,
    /// `Leaf`, with the data 7.
    Inside,
    /// `Region`, with its initial transition.
    Region,
    /// The history of `Region`.
    Recall,
    /// `Rest`.
    Parked,
    /// `Finished`, which completes the submachine state.
    Done,
}

/// The entry points of a `Mini`.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum MiniEntry {
    /// The initial transition of the child.
    Initial,
    /// `Byte`.
    Skip,
    /// `Over`, which completes the submachine state.
    Last,
}

/// Returns the entry point of `Alpha` that the guard bits `GUARD_C` and
/// `GUARD_D` of `bits` select.
pub fn alpha_entry(bits: u32) -> GadgetEntry {
    match (bits & GUARD_C != 0, bits & GUARD_D != 0) {
        (true, true) => GadgetEntry::Initial,
        (true, false) => GadgetEntry::Region,
        (false, true) => GadgetEntry::Recall,
        (false, false) => GadgetEntry::Inside,
    }
}

/// Returns the entry point of `Beta` that the guard bits `GUARD_C` and `GUARD_D`
/// of `bits` select.
pub fn beta_entry(bits: u32) -> GadgetEntry {
    match (bits & GUARD_C != 0, bits & GUARD_D != 0) {
        (true, true) => GadgetEntry::Initial,
        (true, false) => GadgetEntry::Parked,
        (false, true) => GadgetEntry::Done,
        (false, false) => GadgetEntry::Inside,
    }
}

/// Returns the entry point of `Gamma` that the guard bits `GUARD_C` and
/// `GUARD_D` of `bits` select.
pub fn gamma_entry(bits: u32) -> MiniEntry {
    match (bits & GUARD_C != 0, bits & GUARD_D != 0) {
        (true, true) => MiniEntry::Initial,
        (true, false) => MiniEntry::Last,
        (false, _) => MiniEntry::Skip,
    }
}

// MARK: Event kinds of the parent

/// `Idle` and `Held` go to `Alpha`.
pub const GO_ALPHA: u32 = 0;
/// `Idle` and `Group` go to `Beta`.
pub const GO_BETA: u32 = 1;
/// `Idle` and `Group` go to `Gamma`.
pub const GO_GAMMA: u32 = 2;
/// `Group` and `Beta` go to `Idle`.
pub const HOME: u32 = 3;
/// `Idle` and `Gamma` go to the history of `Group`.
pub const RECALL: u32 = 4;
/// `Idle` and `Beta` go to `Group`.
pub const CLUSTER: u32 = 5;
/// A local transition of `Group` to `Held`.
pub const SETTLE: u32 = 6;
/// A state handles the event and stays.
pub const PING: u32 = 7;
/// `Idle` and `Held` go to `Alpha` through an entry point of its `Gadget`. The
/// guard bits `GUARD_C` and `GUARD_D` of the event select the entry point.
pub const VIA_ALPHA: u32 = 8;
/// `Idle` and `Group` go to `Beta` through an entry point of its `Gadget`. The
/// guard bits `GUARD_C` and `GUARD_D` select the entry point.
pub const VIA_BETA: u32 = 9;
/// `Idle` goes to `Gamma` through an entry point of its `Mini`. The guard bits
/// `GUARD_C` and `GUARD_D` select the entry point.
pub const VIA_GAMMA: u32 = 10;
// MARK: Event kinds of Gadget

/// The first kind that a `Gadget` answers.
pub const GADGET: u32 = 11;
/// `Leaf` handles the event. `Alpha` handles it if the child does not.
pub const G_NOTE: u32 = GADGET;
/// `Leaf` goes to `Side`, `Side` goes to `Leaf`, and `Rest` goes to `Region`.
pub const G_STEP: u32 = GADGET + 1;
/// `Leaf` goes to `Finished`, `Side` goes to `Sealed`, and `Rest` goes to
/// `Finished`.
pub const G_FINISH: u32 = GADGET + 2;
/// `Side` goes to terminate, and `Region` goes to `Rest`.
pub const G_STOP: u32 = GADGET + 3;
/// `Region` goes to itself. `Alpha` handles the event if the child does not.
pub const G_CLASH: u32 = GADGET + 4;
/// `Rest` and `Alpha` defer the event.
pub const G_HOLD: u32 = GADGET + 5;
/// `Rest` goes to the history of `Region`. `Beta` handles the event if the
/// child does not.
pub const G_REACH: u32 = GADGET + 6;
/// `Leaf` and `Rest` go to the exit point `Done`, and `Side` goes to the exit
/// point `Failed`.
pub const G_QUIT: u32 = GADGET + 7;
/// `Region` goes to the exit point `Failed`.
pub const G_BAIL: u32 = GADGET + 8;
/// `Leaf` and `Side` go to a choice. If the guard bits `GUARD_C` and `GUARD_D`
/// are set, the choice goes to the exit point `Failed`. If only `GUARD_C` is
/// set, it goes to the exit point `Picked`, and otherwise to `Side`.
pub const G_PICK: u32 = GADGET + 9;

// MARK: Event kinds of Mini

/// The first kind that a `Mini` answers.
pub const MINI: u32 = GADGET + 10;
/// `Bit` handles the event.
pub const M_NOTE: u32 = MINI;
/// `Bit` goes to `Byte`, and `Byte` goes to `Over`.
pub const M_NEXT: u32 = MINI + 1;
/// `Bit` goes to terminate.
pub const M_END: u32 = MINI + 2;
/// `Bit` and `Byte` go to the exit point `Bye`.
pub const M_LEAVE: u32 = MINI + 3;
/// `Bit` and `Byte` go to a choice. If the guard bit `GUARD_C` is set, the
/// choice goes to the exit point `Bye`, and otherwise to `Byte`.
pub const M_PICK: u32 = MINI + 4;
/// `Bit` goes to `Bite`, and `Bite` goes to `Over`. The completion function of
/// `Bite` answers the exit point `Bye` if the guard bit `GUARD_B` is set. If
/// only `GUARD_A` is set, it answers the choice that `M_PICK` also reaches.
pub const M_RELAY: u32 = MINI + 5;

/// The number of event kinds of the parent and of its children.
pub const KINDS: u32 = MINI + 6;

/// Returns the kinds that a `Gadget` answers.
pub fn gadget_kinds() -> Range<u32> {
    GADGET..MINI
}

/// Returns the kinds that a `Mini` answers.
pub fn mini_kinds() -> Range<u32> {
    MINI..KINDS
}

// MARK: Child events

/// The event of a `Gadget`: an event of the parent that has a kind of a
/// `Gadget`.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct GadgetInput(pub Input);

impl SubEvent<Input> for GadgetInput {
    fn project(event: Input) -> Result<Self, Input> {
        match gadget_kinds().contains(&event.kind) {
            true => Ok(Self(event)),
            false => Err(event),
        }
    }

    fn embed(self) -> Input {
        self.0
    }
}

/// The event of a `Mini`: an event of the parent that has a kind of a `Mini`.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct MiniInput(pub Input);

impl SubEvent<Input> for MiniInput {
    fn project(event: Input) -> Result<Self, Input> {
        match mini_kinds().contains(&event.kind) {
            true => Ok(Self(event)),
            false => Err(event),
        }
    }

    fn embed(self) -> Input {
        self.0
    }
}
