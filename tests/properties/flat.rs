//! The `flat` fixture: four states in the top region, without hierarchy.
//!
//! ```plain
//! Idle
//! Run (data)
//! Wait
//! Over (final)
//! ```
//!
//! `Idle` and `Run` answer each kind of event, and `Wait` answers a few. `Run`
//! carries data, has a completion function and can end the machine through an
//! exit point. `Idle` can end it through terminate and through the final state
//! `Over`. The guard bits of an event choose between the rules of a state.

#[cfg(feature = "macros")]
mod awaitable_generated;
mod awaitable_hand_written;
mod description;
#[cfg(feature = "macros")]
mod generated;
mod hand_written;

#[cfg(feature = "macros")]
pub use awaitable_generated::Cycle as AwaitableGenerated;
pub use awaitable_hand_written::Cycle as AwaitableHandWritten;
#[cfg(feature = "macros")]
pub use generated::Cycle as Generated;
pub use hand_written::Cycle as HandWritten;

use crate::model::Name;

// MARK: Vocabulary

/// The effects of the transitions.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Effect {
    Boot,
    Start,
    Restart,
    Stop,
    Halt,
    Leave,
    Completed,
    Wake,
}

impl Effect {
    /// Returns the name that the description and the trace give the effect.
    pub fn name(self) -> Name {
        match self {
            Self::Boot => "Boot",
            Self::Start => "Start",
            Self::Restart => "Restart",
            Self::Stop => "Stop",
            Self::Halt => "Halt",
            Self::Leave => "Leave",
            Self::Completed => "Completed",
            Self::Wake => "Wake",
        }
    }
}

/// The ways in which the machine can end through an exit point.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Exit {
    Left,
}

// MARK: Event kinds

/// `Idle` goes to `Run` with the payload as data, `Run` restarts itself or
/// changes its data, and `Wait` goes to `Idle`.
pub const GO: u32 = 0;
/// A state handles the event and stays, or `Run` goes to `Idle`.
pub const PING: u32 = 1;
/// `Idle` defers the event.
pub const HOLD: u32 = 2;
/// `Idle` goes to the final state `Over`, and `Run` goes to `Wait`.
pub const STOP: u32 = 3;
/// `Idle` goes to terminate, and `Run` goes to the exit point.
pub const HALT: u32 = 4;
/// `Idle` goes to the exit point.
pub const LEAVE: u32 = 5;
