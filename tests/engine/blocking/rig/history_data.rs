//! The behaviors of the machine of the history data scenarios.

use sotu::blocking::Behavior;
use sotu::{Never, Outcome, Target};

use crate::machine::counter::{Counter, Record};
use crate::machine::history_data::{Input, Leave, Ledger, Phase, Shelf};

impl Behavior for Ledger {
    fn state_event(
        &mut self,
        state: &mut Phase,
        event: &Input,
        _context: &mut (),
    ) -> Result<Outcome<Self>, Never> {
        let outcome = match (state, *event) {
            (Phase::Idle, Input::Start(value)) => Outcome::Transition(Target::state(
                Phase::Counting(Counter::new(value, &self.log)),
            )),
            (Phase::Idle, Input::Resume) => Outcome::Transition(Target::history(Shelf)),
            (Phase::Counting(counter), event) => {
                self.log.borrow_mut().push(Record::Event(counter.value));

                match event {
                    Input::Increment => {
                        counter.value += 1;

                        Outcome::Handled
                    }
                    Input::Stop => Outcome::Transition(Target::state(Phase::Idle)),
                    Input::Through => Outcome::Transition(Target::choice(Leave)),
                    Input::Start(_) | Input::Resume => Outcome::Unhandled,
                }
            }
            (Phase::Idle | Phase::Resting, _) => Outcome::Unhandled,
        };

        Ok(outcome)
    }

    fn composite_event(
        &mut self,
        _composite: Shelf,
        _event: &Input,
        _context: &mut (),
    ) -> Result<Outcome<Self>, Never> {
        Ok(Outcome::Unhandled)
    }

    fn state_entry(&mut self, state: &mut Phase, _context: &mut ()) -> Result<(), Never> {
        if let Phase::Counting(counter) = state {
            self.log.borrow_mut().push(Record::Entry(counter.value));
        }

        Ok(())
    }

    fn state_exit(&mut self, state: &mut Phase, _context: &mut ()) -> Result<(), Never> {
        if let Phase::Counting(counter) = state {
            self.log.borrow_mut().push(Record::Exit(counter.value));
            counter.value += self.exit_adds;
        }

        Ok(())
    }

    fn effect(&mut self, effect: Never, _context: &mut ()) -> Result<(), Never> {
        match effect {}
    }

    fn choice(&mut self, _choice: Leave, _context: &mut ()) -> Result<Target<Self>, Never> {
        self.log.borrow_mut().push(Record::Choice);

        Ok(Target::state(Phase::Idle))
    }
}
