//! The behaviors of the machine of the drop order scenarios.

use sotu::blocking::Behavior;
use sotu::{Never, Outcome, Target};

use crate::machine::chain::{Leaf, Level};

impl Behavior for Level {
    fn state_event(
        &mut self,
        _state: &mut Leaf,
        _event: &(),
        _context: &mut (),
    ) -> Result<Outcome<Self>, Never> {
        Ok(Outcome::Unhandled)
    }

    fn composite_event(
        &mut self,
        composite: Never,
        _event: &(),
        _context: &mut (),
    ) -> Result<Outcome<Self>, Never> {
        match composite {}
    }

    fn effect(&mut self, effect: Never, _context: &mut ()) -> Result<(), Never> {
        match effect {}
    }

    fn choice(&mut self, choice: Never, _context: &mut ()) -> Result<Target<Self>, Never> {
        match choice {}
    }
}
