//! The `hierarchy` fixture: three levels of states, a final state in each
//! region and state-local data.
//!
//! ```plain
//! Idle
//! Done (final)
//! Run
//!   Work
//!     Step (data)
//!     Pause
//!     Sealed (final)
//!   Rest
//!   Closed (final)
//! ```
//!
//! Every state except the final states has an entry and an exit behavior. `Run`,
//! `Work` and `Rest` have a completion function. The initial transition of `Run`
//! goes to `Work`, and the initial transition of `Work` goes to `Step`. The
//! machine leaves through the exit points `Finished` and `Aborted` and through
//! terminate. The fixture exists with and without a recovery function. The
//! recovery function names `Step`.
//!
//! The handlers and the completion functions choose their answer from the kind
//! and the guard bits of the event. The cases of the guard bits are in
//! "description.rs".

#[cfg(feature = "macros")]
mod awaitable_generated;
mod awaitable_hand_written;
mod description;
#[cfg(feature = "macros")]
mod generated;
mod hand_written;

#[cfg(feature = "macros")]
pub use awaitable_generated::plain::Hierarchy as AwaitableGenerated;
#[cfg(feature = "macros")]
pub use awaitable_generated::recovering::Hierarchy as AwaitableGeneratedRecovering;
pub use awaitable_hand_written::Hierarchy as AwaitableHandWritten;
#[cfg(feature = "macros")]
pub use generated::plain::Hierarchy as Generated;
#[cfg(feature = "macros")]
pub use generated::recovering::Hierarchy as GeneratedRecovering;
pub use hand_written::Hierarchy as HandWritten;

use crate::model::Name;

// MARK: Vocabulary

/// The effects of the transitions.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Effect {
    Start,
    RunInitial,
    WorkInitial,
    Taken,
    Left,
    Completed,
    Recovered,
}

impl Effect {
    /// Returns the name that the description and the trace give the effect.
    pub fn name(self) -> Name {
        match self {
            Self::Start => "Start",
            Self::RunInitial => "RunInitial",
            Self::WorkInitial => "WorkInitial",
            Self::Taken => "Taken",
            Self::Left => "Left",
            Self::Completed => "Completed",
            Self::Recovered => "Recovered",
        }
    }
}

/// The ways in which the machine can end through an exit point.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Exit {
    Finished,
    Aborted,
}

impl Exit {
    /// Returns the name that the description and the trace give the exit
    /// point.
    pub fn name(self) -> Name {
        match self {
            Self::Finished => "Finished",
            Self::Aborted => "Aborted",
        }
    }
}

// MARK: Event kinds

/// `Idle` goes to `Step`, with the payload as data.
pub const ENTER: u32 = 0;
/// A state handles the event and stays.
pub const PING: u32 = 1;
/// `Step` goes to `Pause`, `Pause` goes to `Step` or `Rest`, and `Rest` goes to
/// `Work`.
pub const SWAP: u32 = 2;
/// A transition to the composite state that contains the source.
pub const UP: u32 = 3;
/// An external transition of a composite state to itself.
pub const AGAIN: u32 = 4;
/// A local transition of a composite state to a state that it contains.
pub const LOCAL: u32 = 5;
/// `Run` goes to `Idle`.
pub const LEAVE: u32 = 6;
/// `Work` goes to its final state.
pub const SEAL: u32 = 7;
/// `Run` goes to its final state.
pub const CLOSE: u32 = 8;
/// The end of the machine: `Idle` goes to its final state, `Step` to terminate
/// and `Pause` and `Run` to an exit point.
pub const END: u32 = 9;
/// `Idle` and `Pause` defer the event.
pub const HOLD: u32 = 10;
