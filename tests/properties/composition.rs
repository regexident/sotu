//! The `composition` fixture: a parent machine with six submachine states
//! that run three child types.
//!
//! ```plain
//! Parent                                 Gadget (child, recovers)
//!   Idle                                   Region (shallow history)
//!   Group (shallow history)                  Leaf (data)
//!     Held                                   Side
//!     Alpha: submachine state of Gadget      Sealed (final)
//!   Beta: submachine state of Gadget       Rest
//!   Gamma: submachine state of Mini        Finished (final)
//!   Delta: submachine state of Nest
//!   Depot (deep history)                 Mini (child, no recovery)
//!     Epsilon: submachine of Gadget        Bit
//!     Zeta: submachine of Nest             Bite
//!                                          Byte
//!                                          Over (final)
//!
//!                                        Nest (child, no recovery)
//!                                          Lobby
//!                                          Bay: submachine state of Mini
//! ```
//!
//! `Alpha`, `Beta` and `Epsilon` run three instances of `Gadget`. Each instance
//! has its own data and its own history. `Gamma` runs a `Mini`. Every state
//! except the final states has an entry and an exit behavior, and a submachine
//! state has them too.
//!
//! `Depot` has deep history, so a transition to its history restores `Epsilon`
//! or `Zeta` at the record of its child. `Zeta` runs a `Nest`, so this restore
//! can go through two submachine states. The events `GO_EPSILON`, `GO_ZETA`
//! and `REOPEN` enter the states of `Depot`. A continuation of `Epsilon` can
//! target the history of `Depot`. It can also target a choice of the parent
//! outside `Depot`, so `Depot` exits after `Epsilon` and before the choice.
//!
//! A restore needs an exit of `Depot` and a later transition to its history, so
//! the fixture makes both frequent in a random sequence. `Idle` also goes to the
//! history for `G_NOTE`, `M_NOTE` and `N_NOTE`, and `Depot` also goes to `Idle`
//! for `CLUSTER` and `PING`.
//!
//! The parent answers the kinds below `GADGET`, a `Gadget` answers the kinds
//! from `GADGET` to `MINI`, and a `Mini` answers the kinds from `MINI` on. The
//! event map of a submachine state passes an event to the child only if the
//! kind of the event is one of the kinds of the child. `Beta` names the map
//! `BetaMap`, which also declines `G_NOTE`. The handler of a submachine state
//! and the handler of `Group` answer the events that the child does not handle.
//! Some of these events have the kind of the child, so a test sees the order of
//! the offers: the child first, then the handler of the submachine state, then
//! `Group`.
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
//! An entry point of a `Gadget` can also go to an exit point, so that the child
//! leaves during its entry. `VIA_ALPHA` with `GUARD_C` and `GUARD_D` selects
//! the one that goes to `Done`. With `GUARD_B` also, the choice of the parent
//! enters `Alpha` again through the one that goes to `Failed`, and the
//! continuation of `Alpha` then ends the machine.
//!
//! `Delta` runs a `Nest`, and the `Nest` runs a `Mini` in its submachine state
//! `Bay`. The continuation of `Bay` maps the exit point `Bye` of the `Mini` to
//! the exit point `Chain` of the `Nest`. The continuation of `Delta` maps
//! `Chain` and `Out` to choices of the parent. The events `GO_DELTA` and
//! `VIA_DELTA` enter `Delta`. A choice of the `Mini` can pick the exit point
//! `Bye`, so a choice of a child that runs inside two submachine states can end
//! in a target of the parent. The completion function of the state `Bite` of the
//! `Mini` can answer the exit point `Bye` or that choice, so a completion
//! transition can end in a target of the parent in the same way.
//!
//! The handlers and the completion functions choose their answer from the kind
//! and the guard bits of the event. The cases of the guard bits are in
//! "description.rs".
//!
//! Each machine of the fixture has one source definition. A macro writes it for
//! the blocking engine and for the awaitable engine.
//!
//! The tests in "reach.rs" show that the random sequences of the property tests
//! reach each exit case of the fixture.

pub mod description;
mod gadget;
mod generated;
mod mini;
mod nest;
#[cfg(test)]
mod reach;

pub(crate) use generated::awaitable::plain::Parent as AwaitableGenerated;
pub(crate) use generated::awaitable::recovering::Parent as AwaitableGeneratedRecovering;
pub(crate) use generated::blocking::plain::Parent as Generated;
pub(crate) use generated::blocking::recovering::Parent as GeneratedRecovering;

use std::ops::Range;

use sotu::{EventMap, SubEvent};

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
    NestStart,
    DepotInitial,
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
            Self::NestStart => "NestStart",
            Self::DepotInitial => "DepotInitial",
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

/// The exit points of a `Nest`.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum NestExit {
    /// `Lobby` leaves.
    Out,
    /// The continuation of `Bay` maps the exit point `Bye` of its `Mini` to this
    /// exit point.
    Chain,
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
    /// The exit point `Done`, so the child leaves during its entry.
    Leave,
    /// The exit point `Failed`, so the child leaves during its entry.
    Abort,
}

/// The entry points of a `Nest`.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum NestEntry {
    /// The initial transition of the child.
    Initial,
    /// `Lobby`.
    Lobby,
    /// `Bay`, through its initial transition.
    Bay,
    /// `Bay`, through the entry point `Skip` of its `Mini`.
    Deep,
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
        (true, true) => GadgetEntry::Leave,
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

/// Returns the entry point of `Delta` that the guard bits `GUARD_C` and
/// `GUARD_D` of `bits` select.
pub fn delta_entry(bits: u32) -> NestEntry {
    match (bits & GUARD_C != 0, bits & GUARD_D != 0) {
        (true, true) => NestEntry::Initial,
        (true, false) => NestEntry::Lobby,
        (false, true) => NestEntry::Bay,
        (false, false) => NestEntry::Deep,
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
/// `Idle` goes to `Delta`.
pub const GO_DELTA: u32 = 11;
/// `Idle` goes to `Delta` through an entry point of its `Nest`. The guard bits
/// `GUARD_C` and `GUARD_D` select the entry point.
pub const VIA_DELTA: u32 = 12;
/// `Idle` and `Depot` go to `Epsilon`.
pub const GO_EPSILON: u32 = 13;
/// `Idle` and `Depot` go to `Zeta`.
pub const GO_ZETA: u32 = 14;
/// `Idle` goes to the history of `Depot`. It does the same for `G_NOTE`,
/// `M_NOTE` and `N_NOTE`.
pub const REOPEN: u32 = 15;

// MARK: Event kinds of Gadget

/// The first kind that a `Gadget` answers.
pub const GADGET: u32 = 16;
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
/// `Leaf` goes to the composite state `Chute` in `Region`, whose initial
/// transition goes to the exit point `Done`.
pub const G_CHUTE: u32 = GADGET + 10;

// MARK: Event kinds of Mini

/// The first kind that a `Mini` answers.
pub const MINI: u32 = GADGET + 11;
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

// MARK: Event kinds of Nest

/// The first kind that a `Nest` answers. A `Nest` also passes the kinds of a
/// `Mini` to the `Mini` in its submachine state.
pub const NEST: u32 = MINI + 6;
/// `Lobby` handles the event. `Delta` handles it if the child does not.
pub const N_NOTE: u32 = NEST;
/// `Lobby` goes to `Bay`.
pub const N_STEP: u32 = NEST + 1;
/// `Lobby` goes to the exit point `Out`.
pub const N_QUIT: u32 = NEST + 2;
/// `Bay` goes to `Lobby`.
pub const N_BACK: u32 = NEST + 3;

/// The number of event kinds of the parent and of its children.
pub const KINDS: u32 = NEST + 4;

/// Returns the kinds that a `Gadget` answers.
pub fn gadget_kinds() -> Range<u32> {
    GADGET..MINI
}

/// Returns the kinds that a `Mini` answers.
pub fn mini_kinds() -> Range<u32> {
    MINI..NEST
}

/// Returns the kinds that a `Nest` answers: its own kinds and the kinds of the
/// `Mini` in its submachine state.
pub fn nest_kinds() -> Range<u32> {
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

/// The event of a `Nest`: an event of the parent that has a kind of a `Nest` or
/// of the `Mini` in the submachine state of the `Nest`.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct NestInput(pub Input);

impl SubEvent<Input> for NestInput {
    fn project(event: Input) -> Result<Self, Input> {
        match nest_kinds().contains(&event.kind) {
            true => Ok(Self(event)),
            false => Err(event),
        }
    }

    fn embed(self) -> Input {
        self.0
    }
}

/// The event map of `Beta`. It differs from the `SubEvent` implementation of
/// `GadgetInput` in one kind: it declines `G_NOTE`, which a `Gadget` answers.
/// The handler of `Beta` thus receives an event of this kind first. The child
/// events of the map are the events that it projects.
pub struct BetaMap;

impl EventMap<Input, GadgetInput> for BetaMap {
    fn project(event: Input) -> Result<GadgetInput, Input> {
        match event.kind {
            G_NOTE => Err(event),
            _ => GadgetInput::project(event),
        }
    }

    fn embed(event: GadgetInput) -> Input {
        event.embed()
    }
}

impl SubEvent<NestInput> for MiniInput {
    fn project(event: NestInput) -> Result<Self, NestInput> {
        match mini_kinds().contains(&event.0.kind) {
            true => Ok(Self(event.0)),
            false => Err(event),
        }
    }

    fn embed(self) -> NestInput {
        NestInput(self.0)
    }
}
