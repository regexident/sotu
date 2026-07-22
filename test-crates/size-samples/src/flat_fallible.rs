//! The machine of "flat.rs" with an error type of its own.
//!
//! The machine has the same states and the same answers as the machine of
//! "flat.rs", except that `Other` fails. The two samples differ in the failure
//! path only. The difference of their sizes is the cost of the error type, and
//! the size of "flat.rs" shows that a machine with the error type `Never` pays
//! nothing for it.

use sotu::blocking::StateMachine;
use sotu::prelude::*;

/// The events of the machine.
#[derive(Copy, Clone)]
pub enum Press {
    Toggle,
    Dim,
    Other,
}

/// The error of the machine.
pub struct Jam;

/// `Dim` is consumed without a transition, and `Other` fails.
pub struct Lamp;

#[state_machine(initial = State::Off, error = Jam)]
impl Lamp {
    #[state]
    fn off(event: &Press) -> Result<Outcome<Self>, Jam> {
        match event {
            Press::Toggle => Ok(Transition(State::On.into())),
            Press::Dim => Ok(Handled),
            Press::Other => Err(Jam),
        }
    }

    #[state]
    fn on(event: &Press) -> Result<Outcome<Self>, Jam> {
        match event {
            Press::Toggle => Ok(Transition(State::Off.into())),
            Press::Dim => Ok(Handled),
            Press::Other => Err(Jam),
        }
    }
}

export_size!(LAYOUT_FLAT_FALLIBLE_WRAPPER, StateMachine<Lamp>);
export_size!(LAYOUT_FLAT_FALLIBLE_STATE, State);

/// Creates the machine if `slot` is empty, and then handles `event`.
///
/// The function returns 0 if the creation of the machine fails.
#[unsafe(no_mangle)]
pub fn size_sample_flat_fallible(slot: &mut Option<StateMachine<Lamp>>, event: Press) -> u8 {
    let machine = match slot.take() {
        Some(machine) => machine,
        None => match Lamp.state_machine().try_init(&mut ()) {
            Ok(machine) => machine,
            Err(_) => return 0,
        },
    };
    let machine = slot.insert(machine);

    crate::response_code(machine.handle(event, &mut ()))
}
