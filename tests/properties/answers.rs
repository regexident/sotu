//! Short forms of the answers and conditions that the descriptions of the
//! fixtures repeat.
//!
//! Only the descriptions use them, so the fixture machines stay apart from the
//! description of the model.

use crate::model::{Answer, Condition, Name, Target};

/// Returns the answer that goes to the vertex `name` with the effect `effect`.
pub fn go(name: Name, effect: Name) -> Answer {
    Answer::Transition(Target::vertex(name).with_effect(effect))
}

/// Returns the answer that goes to the vertex `name` without an effect.
pub fn go_plain(name: Name) -> Answer {
    Answer::Transition(Target::vertex(name))
}

/// Returns the answer that goes to the history of `composite` with the effect
/// `Taken`.
pub fn recall(composite: Name) -> Answer {
    Answer::Transition(Target::history(composite).with_effect("Taken"))
}

/// Returns the condition that holds if the event has the guard bit `bit`.
pub fn with_bit(bit: u32) -> Condition {
    Condition::ANY.with_bits_set(bit)
}
