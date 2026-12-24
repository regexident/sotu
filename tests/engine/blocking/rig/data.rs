//! The behaviors of the machine of the data scenarios.

use sotu::blocking::Behavior;
use sotu::{Never, Outcome, Target};

use crate::machine::data::{Counter, Input, Left, Moved, Phase, Record, Refused, Tally};

impl Behavior for Tally {
    fn state_event(
        &mut self,
        state: &mut Phase,
        event: &Input,
        _context: &mut (),
    ) -> Result<Outcome<Self>, Refused> {
        let outcome = match (state, *event) {
            (Phase::Idle, Input::Start(value)) => Outcome::Transition(Target::state(
                Phase::Counting(Counter::new(value, &self.log)),
            )),
            (Phase::Counting(counter), event) => {
                self.log.borrow_mut().push(Record::Event(counter.value));

                match event {
                    Input::Increment => {
                        counter.value += 1;

                        Outcome::Handled
                    }
                    Input::Stop => Outcome::Transition(Target::state(Phase::Idle).with(Moved)),
                    Input::Restart(value) => Outcome::Transition(
                        Target::state(Phase::Counting(Counter::new(value, &self.log))).with(Moved),
                    ),
                    Input::Quit => Outcome::Transition(Target::exit(Left).with(Moved)),
                    Input::Start(_) => Outcome::Unhandled,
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
    ) -> Result<Outcome<Self>, Refused> {
        match composite {}
    }

    fn state_entry(&mut self, state: &mut Phase, _context: &mut ()) -> Result<(), Refused> {
        if let Phase::Counting(counter) = state {
            self.log.borrow_mut().push(Record::Entry(counter.value));
        }

        Ok(())
    }

    fn state_exit(&mut self, state: &mut Phase, _context: &mut ()) -> Result<(), Refused> {
        let Phase::Counting(counter) = state else {
            return Ok(());
        };

        self.log.borrow_mut().push(Record::Exit(counter.value));

        match self.refuse_exit {
            true => Err(Refused),
            false => Ok(()),
        }
    }

    fn state_completion(
        &mut self,
        state: &mut Phase,
        _context: &mut (),
    ) -> Result<Outcome<Self>, Refused> {
        if let Phase::Counting(counter) = state {
            self.log
                .borrow_mut()
                .push(Record::Completion(counter.value));
        }

        Ok(Outcome::Unhandled)
    }

    fn effect(&mut self, _effect: Moved, _context: &mut ()) -> Result<(), Refused> {
        self.log.borrow_mut().push(Record::Effect);

        Ok(())
    }

    fn choice(&mut self, choice: Never, _context: &mut ()) -> Result<Target<Self>, Refused> {
        match choice {}
    }

    fn recovery(&mut self, _error: &Refused, _context: &mut ()) -> Option<Target<Self>> {
        let value = self.recovery_value?;

        self.log.borrow_mut().push(Record::Recovery);

        Some(Target::state(Phase::Counting(Counter::new(
            value, &self.log,
        ))))
    }
}
