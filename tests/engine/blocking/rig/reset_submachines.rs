//! The behaviors of the machine of the scenarios of the reset of the
//! submachines.

use sotu::blocking::Behavior;
use sotu::{Never, Outcome, Target};

use crate::machine::reset_submachines::{Hangar, Phase};

impl Behavior for Hangar {
    fn state_event(
        &mut self,
        _state: &mut Phase,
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

    fn state_entry(&mut self, _state: &mut Phase, _context: &mut ()) -> Result<(), Never> {
        self.log.push("idle.entry");

        Ok(())
    }

    fn effect(&mut self, effect: Never, _context: &mut ()) -> Result<(), Never> {
        match effect {}
    }

    fn choice(&mut self, choice: Never, _context: &mut ()) -> Result<Target<Self>, Never> {
        match choice {}
    }
}
