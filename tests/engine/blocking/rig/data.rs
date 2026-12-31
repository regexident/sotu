//! The behaviors of the machine of the data scenarios.

use sotu::blocking::Behavior;
use sotu::{Never, Outcome, Target};

use crate::machine::counter::{Counter, Record};
use crate::machine::data::{Input, Moved, Phase, Tally};

impl Behavior for Tally {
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
            (Phase::Counting(counter), event) => {
                self.log.borrow_mut().push(Record::Event(counter.value));

                match event {
                    Input::Stop => Outcome::Transition(Target::state(Phase::Idle).with(Moved)),
                    Input::Start(value) => Outcome::Transition(Target::state(Phase::Counting(
                        Counter::new(value, &self.log),
                    ))),
                }
            }
            (Phase::Idle, _) => Outcome::Unhandled,
        };

        Ok(outcome)
    }

    fn composite_event(
        &mut self,
        composite: Never,
        _event: &Input,
        _context: &mut (),
    ) -> Result<Outcome<Self>, Never> {
        match composite {}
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
        }

        Ok(())
    }

    fn state_completion(
        &mut self,
        state: &mut Phase,
        _context: &mut (),
    ) -> Result<Outcome<Self>, Never> {
        if let Phase::Counting(counter) = state {
            self.log
                .borrow_mut()
                .push(Record::Completion(counter.value));
        }

        Ok(Outcome::Unhandled)
    }

    fn effect(&mut self, _effect: Moved, _context: &mut ()) -> Result<(), Never> {
        self.log.borrow_mut().push(Record::Effect);

        Ok(())
    }

    fn choice(&mut self, choice: Never, _context: &mut ()) -> Result<Target<Self>, Never> {
        match choice {}
    }
}
