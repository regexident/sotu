//! A door: a blocking machine in a crate of its own.
//!
//! The crate knows nothing about a parent machine. A parent uses [`Door`] as
//! the child of a submachine state through the public items of this crate.
//!
//! ```plain
//! initial: Shut
//! entry point Unlocked: Ajar, with the effect Unlatch
//!
//! Shut  -- Push --> Ajar
//! Ajar  -- Push / Swing --> Open
//! Open  -- Walk --> exit point Through
//! ```
//!
//! Each behavior adds one line to the log of the [`Frame`].

#![forbid(unsafe_code)]
#![deny(missing_docs)]

use sotu::prelude::*;
use sotu_macros::{Event, state_machine};

/// Pushes the door.
#[derive(Debug)]
pub struct Push;

/// Walks through the door.
#[derive(Debug)]
pub struct Walk;

/// The events of the door.
#[derive(Event, Debug)]
pub enum Signal {
    /// Pushes the door.
    Push(Push),
    /// Walks through the door.
    Walk(Walk),
}

/// The context of the door.
pub struct Frame<'data> {
    /// The lines that the behaviors write, in the order of the calls.
    pub log: &'data mut Vec<&'static str>,
}

/// The effects of the transitions of the door.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Effect {
    /// Releases the latch.
    Unlatch,
    /// Swings the door open.
    Swing,
}

/// The entry points of the door.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Entry {
    /// Enters a door that is not locked, which is then ajar.
    Unlocked,
}

/// The exit points of the door.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Exit {
    /// A person went through the door.
    Through,
}

/// The door.
pub struct Door;

#[state_machine(
    initial = State::Shut,
    event = Signal,
    context = frame: Frame<'data>,
    effect = Effect,
    entry_point = Entry,
    exit_point = Exit,
    derive(Copy, Clone, Eq, PartialEq, Debug),
)]
impl Door {
    #[entry_point]
    fn enter_at(entry_point: Entry) -> Target<Self> {
        match entry_point {
            Entry::Unlocked => Target::from(State::Ajar).with(Effect::Unlatch),
        }
    }

    #[effect]
    fn run(effect: Effect, frame: &mut Frame<'_>) {
        frame.log.push(match effect {
            Effect::Unlatch => "door.unlatch",
            Effect::Swing => "door.swing",
        });
    }

    #[state(entry = shut_entry)]
    fn shut(event: &Signal) -> Outcome<Self> {
        match event {
            Signal::Push(_) => Transition(State::Ajar.into()),
            Signal::Walk(_) => Unhandled,
        }
    }

    fn shut_entry(frame: &mut Frame<'_>) {
        frame.log.push("shut.entry");
    }

    #[state(entry = ajar_entry, exit = ajar_exit)]
    fn ajar(event: &Signal) -> Outcome<Self> {
        match event {
            Signal::Push(_) => Transition(Target::from(State::Open).with(Effect::Swing)),
            Signal::Walk(_) => Unhandled,
        }
    }

    fn ajar_entry(frame: &mut Frame<'_>) {
        frame.log.push("ajar.entry");
    }

    fn ajar_exit(frame: &mut Frame<'_>) {
        frame.log.push("ajar.exit");
    }

    #[state(entry = open_entry, exit = open_exit)]
    fn open(event: &Signal) -> Outcome<Self> {
        match event {
            Signal::Walk(_) => Transition(Target::exit(Exit::Through)),
            Signal::Push(_) => Unhandled,
        }
    }

    fn open_entry(frame: &mut Frame<'_>) {
        frame.log.push("open.entry");
    }

    fn open_exit(frame: &mut Frame<'_>) {
        frame.log.push("open.exit");
    }
}
