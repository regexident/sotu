//! A machine whose composite state `Deck` records deep history.
//!
//! The sample `history_none` has the same states and the same transitions
//! without history. The difference of the two rows of the report is the cost of
//! history.

use sotu::blocking::StateMachine;
use sotu::prelude::*;

/// The events of the machine.
#[derive(Copy, Clone)]
pub enum Signal {
    /// Answered by `Idle`: a transition to the history of `Deck`.
    Open,
    /// Answered by `Ready` and `Verse`: a transition to the other leaf.
    Swap,
    /// Answered by `Deck`: a transition to `Idle`, which records the leaf in the
    /// history of `Deck`.
    Close,
}

/// A machine with these states:
///
/// ```plain
/// Idle
/// Deck (deep history)
///   Ready
///   Track
///     Verse
/// ```
pub struct Player;

#[state_machine(initial = State::Idle)]
impl Player {
    #[state]
    fn idle(event: &Signal) -> Outcome<Self> {
        match event {
            Signal::Open => Transition(Target::history(CompositeState::Deck)),
            _ => Unhandled,
        }
    }

    #[composite_state(initial = State::Ready, history = deep)]
    fn deck(event: &Signal) -> Outcome<Self> {
        match event {
            Signal::Close => Transition(Target::from(State::Idle)),
            _ => Unhandled,
        }
    }

    #[state(parent = deck)]
    fn ready(event: &Signal) -> Outcome<Self> {
        match event {
            Signal::Swap => Transition(Target::from(State::Verse)),
            _ => Unhandled,
        }
    }

    #[composite_state(parent = deck, initial = State::Verse)]
    fn track() -> Outcome<Self> {
        Unhandled
    }

    #[state(parent = track)]
    fn verse(event: &Signal) -> Outcome<Self> {
        match event {
            Signal::Swap => Transition(Target::from(State::Ready)),
            _ => Unhandled,
        }
    }
}

export_size!(LAYOUT_HISTORY_WRAPPER, StateMachine<Player>);
export_size!(LAYOUT_HISTORY_STATE, State);

/// Creates the machine if `slot` is empty, and then handles `event`.
#[unsafe(no_mangle)]
pub fn size_sample_history(slot: &mut Option<StateMachine<Player>>, event: Signal) -> u8 {
    let machine = slot.get_or_insert_with(|| Player.state_machine().init(&mut ()));

    crate::response_code(machine.handle(event, &mut ()))
}
