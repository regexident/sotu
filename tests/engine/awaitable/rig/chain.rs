//! The behaviors of the machine of the drop order scenarios.

use sotu::awaitable::Behavior;
use sotu::{Never, Outcome, Target};

use crate::awaitable::pending::suspend;
use crate::machine::chain::{Leaf, Level};

impl Behavior for Level {
    async fn state_event<'ctx, 'data: 'ctx>(
        &mut self,
        _state: &mut Leaf,
        _event: &(),
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, Never> {
        suspend().await;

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
