//! The behaviors of the machine of the scenarios of the reset of the
//! submachines.

use sotu::awaitable::Behavior;
use sotu::{Never, Outcome, Target};

use crate::awaitable::pending::suspend;
use crate::machine::reset_submachines::{Hangar, Phase};

impl Behavior for Hangar {
    async fn state_event<'ctx, 'data: 'ctx>(
        &mut self,
        _state: &mut Phase,
        _event: &(),
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, Never> {
        Ok(Outcome::Unhandled)
    }

    async fn composite_event<'ctx, 'data: 'ctx>(
        &mut self,
        composite: Never,
        _event: &(),
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, Never> {
        match composite {}
    }

    async fn state_entry<'ctx, 'data: 'ctx>(
        &mut self,
        _state: &mut Phase,
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Never> {
        suspend().await;
        self.log.push("idle.entry");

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
        choice: Never,
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Target<Self>, Never> {
        match choice {}
    }
}
