//! A machine of two states without hierarchy.

use sotu::blocking::StateMachine;
use sotu::prelude::*;

/// The events of the machine.
#[derive(Copy, Clone)]
pub enum Press {
    Toggle,
    Dim,
    Other,
}

/// `Dim` is consumed without a transition, and `Other` finds no handler.
pub struct Lamp;

#[state_machine(initial = State::Off)]
impl Lamp {
    #[state]
    fn off(event: &Press) -> Outcome<Self> {
        match event {
            Press::Toggle => Transition(State::On.into()),
            Press::Dim => Handled,
            Press::Other => Unhandled,
        }
    }

    #[state]
    fn on(event: &Press) -> Outcome<Self> {
        match event {
            Press::Toggle => Transition(State::Off.into()),
            Press::Dim => Handled,
            Press::Other => Unhandled,
        }
    }
}

export_size!(LAYOUT_FLAT_WRAPPER, StateMachine<Lamp>);
export_size!(LAYOUT_FLAT_STATE, State);

/// Creates the machine if `slot` is empty, and then handles `event`.
#[unsafe(no_mangle)]
pub fn size_sample_flat(slot: &mut Option<StateMachine<Lamp>>, event: Press) -> u8 {
    let machine = slot.get_or_insert_with(|| Lamp.state_machine().init(&mut ()));

    crate::response_code(machine.handle(event, &mut ()))
}
