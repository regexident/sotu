//! The behaviors of the machine of the data scenarios.

use sotu::awaitable::Behavior;
use sotu::{Never, Outcome, Target};

use crate::awaitable::pending::suspend;
use crate::machine::counter::{Counter, Record};
use crate::machine::data::{Input, Moved, Phase, Tally};

impl Behavior for Tally {
    async fn state_event<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut Phase,
        event: &Input,
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, Never> {
        suspend().await;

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

    async fn composite_event<'ctx, 'data: 'ctx>(
        &mut self,
        composite: Never,
        _event: &Input,
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, Never> {
        match composite {}
    }

    async fn state_entry<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut Phase,
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Never> {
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
    ) -> Result<(), Never> {
        suspend().await;

        if let Phase::Counting(counter) = state {
            self.log.borrow_mut().push(Record::Exit(counter.value));
        }

        Ok(())
    }

    async fn state_completion<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut Phase,
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, Never> {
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
    ) -> Result<(), Never> {
        suspend().await;
        self.log.borrow_mut().push(Record::Effect);

        Ok(())
    }

    async fn choice<'ctx, 'data: 'ctx>(
        &mut self,
        choice: Never,
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Target<Self>, Never> {
        match choice {}
    }
}
