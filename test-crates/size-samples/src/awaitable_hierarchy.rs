//! A machine with four levels of states, with an `async fn` for each function.
//!
//! The machine is the awaitable twin of the sample "hierarchy". Its behaviors
//! never suspend.

use sotu::awaitable::StateMachine;
use sotu::prelude::*;

/// The events of the machine.
#[derive(Copy, Clone)]
pub enum Step {
    /// Answered by `Idle`: a transition to `Deepest`, which crosses the
    /// boundaries of `Top`, `Middle` and `Lower`.
    Descend,
    /// Answered by `Deepest` and `Beside`: a transition to the sibling.
    Sideways,
    /// Answered by `Top`: consumed without a transition.
    Ping,
    /// Answered by `Top`: a transition to `Idle`, which crosses the same
    /// boundaries in the other direction.
    Ascend,
}

/// A machine with these states:
///
/// ```plain
/// Idle
/// Top
///   Middle
///     Lower
///       Deepest
///       Beside
/// ```
pub struct Tower;

#[state_machine(initial = State::Idle)]
impl Tower {
    #[state]
    async fn idle(event: &Step) -> Outcome<Self> {
        match event {
            Step::Descend => Transition(Target::from(State::Deepest)),
            _ => Unhandled,
        }
    }

    #[composite_state(initial = Target::from(CompositeState::Middle))]
    async fn top(event: &Step) -> Outcome<Self> {
        match event {
            Step::Ping => Handled,
            Step::Ascend => Transition(Target::from(State::Idle)),
            _ => Unhandled,
        }
    }

    #[composite_state(parent = top, initial = Target::from(CompositeState::Lower))]
    async fn middle() -> Outcome<Self> {
        Unhandled
    }

    #[composite_state(parent = middle, initial = Target::from(State::Deepest))]
    async fn lower() -> Outcome<Self> {
        Unhandled
    }

    #[state(parent = lower)]
    async fn deepest(event: &Step) -> Outcome<Self> {
        match event {
            Step::Sideways => Transition(Target::from(State::Beside)),
            _ => Unhandled,
        }
    }

    #[state(parent = lower)]
    async fn beside(event: &Step) -> Outcome<Self> {
        match event {
            Step::Sideways => Transition(Target::from(State::Deepest)),
            _ => Unhandled,
        }
    }
}

export_size!(LAYOUT_AWAITABLE_HIERARCHY_WRAPPER, StateMachine<Tower>);
export_size!(LAYOUT_AWAITABLE_HIERARCHY_STATE, State);

/// Creates the machine if `slot` is empty, and then handles `event`.
#[unsafe(no_mangle)]
pub fn size_sample_awaitable_hierarchy(slot: &mut Option<StateMachine<Tower>>, event: Step) -> u8 {
    let machine = slot.get_or_insert_with(|| crate::block_on(Tower.state_machine().init(&mut ())));

    crate::response_code(crate::block_on(machine.handle(event, &mut ())))
}
