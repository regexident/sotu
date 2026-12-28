//! The behaviors of the machine of the history data scenarios.

use sotu::awaitable::Behavior;
use sotu::{Never, Outcome, Target};

use crate::awaitable::pending::suspend;
use crate::machine::counter::{Counter, Record};
use crate::machine::history_data::{Input, Leave, Ledger, Phase, Shelf};

impl Behavior for Ledger {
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

    async fn composite_event<'ctx, 'data: 'ctx>(
        &mut self,
        _composite: Shelf,
        _event: &Input,
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, Never> {
        suspend().await;

        Ok(Outcome::Unhandled)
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
            counter.value += self.exit_adds;
        }

        Ok(())
    }

    async fn effect<'ctx, 'data: 'ctx>(
        &mut self,
        effect: Never,
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Never> {
        match effect {}
    }

    async fn choice<'ctx, 'data: 'ctx>(
        &mut self,
        _choice: Leave,
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Target<Self>, Never> {
        suspend().await;

        self.log.borrow_mut().push(Record::Choice);

        Ok(Target::state(Phase::Idle))
    }
}
