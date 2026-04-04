//! The engine for machines whose behavior does not suspend.
//!
//! A machine runs in this module if it implements [`Behavior`]. The engine
//! calls the behavior of the machine, one call after the other, and returns
//! when the step is complete. Use this module for a machine that has no
//! `async` function.
//!
//! The engine calls the functions of a machine in the order in which UML runs
//! them. A transition runs its effect first. Then the engine enters the
//! composite states from the outermost one inwards, and each entry behavior
//! runs when its state is entered.

mod behavior;

pub use behavior::Behavior;
