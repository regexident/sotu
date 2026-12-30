//! The `pseudostates` fixture: choices, deferral, terminate and an exit point
//! of the root machine.
//!
//! ```plain
//! Idle
//! Over (final)
//! Plant
//!   Warm
//!     Heating (data)
//!     Cooling
//!     choice Mix
//!   Rest
//!   Spent (final)
//!   Pit
//!     Hole
//!     choice Fork
//!   choice Seed
//!   choice Split
//! Shed
//!   Bin
//!     Parcel (data)
//!     Sack
//!     Lid (final)
//! choice Route
//! ```
//!
//! Every state except the final states has an entry and an exit behavior.
//! `Plant` and `Rest` have a completion function. The initial transition of
//! `Plant` goes to the choice `Seed`, and the initial transition of `Warm` goes
//! to `Heating`. The machine leaves through the exit point `Out` and through
//! terminate.
//!
//! `Plant` records shallow history without a default history target. `Warm`
//! records deep history, and its default history target is `Heating` with the
//! data 2. A transition from `Idle` to the history of `Plant` is the only
//! transition from outside to that history. A local transition of `Plant` to its
//! own history records `Plant` with the leaf that was active when the step began,
//! so the restoration enters this leaf and not the initial transition of `Plant`.
//! The initial transition of `Pit` goes to the choice `Fork`, which can leave
//! both `Pit` and `Plant`. A transition from `Rest` to `Pit` keeps `Plant`
//! active in its first segment, so `Plant` records the leaf `Rest` before the
//! choice runs. A transition from `Idle` to `Pit` goes from outside to `Fork`.
//! The history of `Plant` with a recorded leaf in `Pit` enters `Pit` by
//! default, and `Fork` can then leave `Plant` before a new leaf is active.
//!
//! `Shed` records deep history without a default history target, and `Bin`
//! records shallow history with the default history target `Sack`. The initial
//! transitions of `Shed` and `Bin` go to `Bin` and to `Sack`, each with an
//! effect, so that a trace shows whether a history target took the initial
//! transition or the default history target. `Shed` and `Bin` have no choices,
//! so each of their history targets is also reachable from inside.
//!
//! The machine has a counter. The effect `Begin` clears it, and the effect
//! `Tick` adds one. A choice picks its branch from the counter and from the
//! guard bits of the event, so that a random sequence of events reaches every
//! branch. The choices lead to each other, and some of them lead out of their
//! composite state. `Idle` and `Heating` defer events at the leaf level, and
//! `Warm` and `Plant` defer events at the level of a composite state.
//!
//! The handlers, the completion functions and the choices read the kind and the
//! guard bits of the event. The cases are in "description.rs".
//!
//! The fixture exists as a generated blocking machine and a generated awaitable
//! machine, so the module needs the feature `macros`. A `reset` runs the effect
//! `Begin`, which clears the counter. Because of this, a machine that a dropped
//! step poisoned starts again with the same counter as a new machine.

mod description;
mod generated;

pub use generated::awaitable::Pseudostates as AwaitableGenerated;
pub use generated::blocking::Pseudostates as Generated;

use crate::model::Name;

// MARK: Vocabulary

/// The effects of the transitions.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Effect {
    /// Clears the counter of the machine.
    Begin,
    /// Adds one to the counter of the machine.
    Tick,
    Taken,
    PlantInitial,
    WarmInitial,
    ShedInitial,
    BinInitial,
    Completed,
}

impl Effect {
    /// Returns the name that the description and the trace give the effect.
    pub fn name(self) -> Name {
        match self {
            Self::Begin => "Begin",
            Self::Tick => "Tick",
            Self::Taken => "Taken",
            Self::PlantInitial => "PlantInitial",
            Self::WarmInitial => "WarmInitial",
            Self::ShedInitial => "ShedInitial",
            Self::BinInitial => "BinInitial",
            Self::Completed => "Completed",
        }
    }
}

/// The way in which the machine can end through an exit point.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Exit {
    Out,
}

impl Exit {
    /// Returns the name that the description and the trace give the exit
    /// point.
    pub fn name(self) -> Name {
        match self {
            Self::Out => "Out",
        }
    }
}

// MARK: Event kinds

/// `Idle` goes to the choice `Route`.
pub const BEGIN: u32 = 0;
/// `Idle` goes to `Heating`, with the payload as data. `Heating` lies in `Warm`
/// in `Plant`, so the transition enters two composite states below the top
/// region.
pub const ENTER: u32 = 1;
/// `Idle` goes to the composite state `Warm`.
pub const WARM: u32 = 2;
/// `Idle` and `Plant` defer the event, and `Cooling` consumes it.
pub const HOLD: u32 = 3;
/// `Heating` and `Warm` defer the event, and `Plant` goes to `Idle`.
pub const PARK: u32 = 4;
/// `Heating` and `Rest` go to the choice `Split`.
pub const SPLIT: u32 = 5;
/// `Cooling` goes to the choice `Mix`.
pub const MIX: u32 = 6;
/// A local transition of `Warm` to the choice `Mix`, and of `Plant` to the
/// choice `Split`.
pub const LOCAL: u32 = 7;
/// `Heating` and `Cooling` go to each other.
pub const SWAP: u32 = 8;
/// The end of the machine: `Idle` goes to its final state, `Heating` to
/// terminate and `Cooling` to the exit point.
pub const END: u32 = 9;
/// `Rest` goes to the final state of `Plant`.
pub const SEAL: u32 = 10;
/// An external transition of `Plant` to its own choice `Seed`.
pub const AGAIN: u32 = 11;
/// `Idle` goes to the history of `Warm` if the guard bit A is set, to the
/// history of `Shed` if the guard bit B is set, to the history of `Bin` if the
/// guard bit C is set, and to the history of `Plant` otherwise.
pub const RECALL: u32 = 12;
/// `Heating` and `Cooling` go to the history of `Warm`, `Parcel` goes to the
/// history of `Bin`, and `Sack` goes to the history of `Shed`. Each of them is in
/// the composite state of the history. `Plant` goes to its own history with a
/// local transition.
pub const BACK: u32 = 13;
/// `Idle` goes to `Shed`, or to `Parcel` with the payload as data if the guard
/// bit A is set.
pub const SHED: u32 = 14;
/// `Idle` and `Rest` go to `Pit`, and `Pit` goes to `Rest`.
pub const DIG: u32 = 15;
