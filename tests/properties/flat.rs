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

mod description;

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
