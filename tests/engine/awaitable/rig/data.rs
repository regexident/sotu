//! The behaviors of the machine of the data scenarios.

use sotu::awaitable::Behavior;
use sotu::{Never, Outcome, Target};

use crate::awaitable::pending::suspend;
use crate::machine::data::{Counter, Input, Left, Moved, Phase, Record, Refused, Tally};

impl Behavior for Tally {
    async fn state_event<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut Phase,
        event: &Input,
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, Refused> {
        suspend().await;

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

    async fn composite_event<'ctx, 'data: 'ctx>(
        &mut self,
        composite: Never,
        _event: &Input,
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, Refused> {
        match composite {}
    }

    async fn state_entry<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut Phase,
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Refused> {
        suspend().await;

        if let Phase::Counting(counter) = state {
            self.log.borrow_mut().push(Record::Entry(counter.value));
        }

        Ok(())
    }

    async fn state_exit<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut Phase,
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Refused> {
        suspend().await;

        let Phase::Counting(counter) = state else {
            return Ok(());
        };

        self.log.borrow_mut().push(Record::Exit(counter.value));

        match self.refuse_exit {
            true => Err(Refused),
            false => Ok(()),
        }
    }

    async fn state_completion<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut Phase,
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, Refused> {
        suspend().await;

        if let Phase::Counting(counter) = state {
            self.log
                .borrow_mut()
                .push(Record::Completion(counter.value));
        }

        Ok(Outcome::Unhandled)
    }

    async fn effect<'ctx, 'data: 'ctx>(
        &mut self,
        _effect: Moved,
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Refused> {
        suspend().await;
        self.log.borrow_mut().push(Record::Effect);

        Ok(())
    }

    async fn choice<'ctx, 'data: 'ctx>(
        &mut self,
        choice: Never,
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Target<Self>, Refused> {
        match choice {}
    }

    async fn recovery<'ctx, 'data: 'ctx>(
        &mut self,
        _error: &Refused,
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Option<Target<Self>> {
        let value = self.recovery_value?;

        self.log.borrow_mut().push(Record::Recovery);
        suspend().await;

        Some(Target::state(Phase::Counting(Counter::new(
            value, &self.log,
        ))))
    }
}
