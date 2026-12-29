//! The behaviors of the machine of the drop order scenarios.

use std::boxed::Box;

use sotu::awaitable::Behavior;
use sotu::submachine::awaitable::{self, Awaitable, Binding};
use sotu::submachine::{DispatchFailure, Dispatched};
use sotu::{Never, Outcome, Submachine, Target};

use crate::awaitable::pending::suspend;
use crate::machine::chain::{ChainExit, Leaf, Level, Same};

/// The binding of the submachine field of a level.
struct Below;

impl Binding<Level> for Below {
    type Child = Level;
    type Events = Same;

    fn submachine(parent: &Level) -> &Submachine<Level> {
        parent.next.as_deref().expect("the level has a field")
    }

    fn submachine_mut(parent: &mut Level) -> &mut Submachine<Level> {
        parent.next.as_deref_mut().expect("the level has a field")
    }

    fn context<'a, 'ctx, 'data: 'ctx>(context: &'a mut ()) -> &'a mut () {
        context
    }

    fn exit_point(exit_point: ChainExit) -> Target<Level> {
        match exit_point {
            ChainExit::Out => Target::state(Leaf::Idle),
        }
    }
}

impl Behavior for Level {
    async fn state_event<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut Leaf,
        _event: &(),
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, Never> {
        suspend().await;

        Ok(match state {
            Leaf::Nested(_) if self.leaves => Outcome::Transition(Target::exit(ChainExit::Out)),
            _ => Outcome::Unhandled,
        })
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

    // No level offers an event to its child.
    async fn submachine_dispatch<'ctx, 'data: 'ctx>(
        &mut self,
        _state: &Leaf,
        event: (),
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Dispatched<Self>, DispatchFailure<Self>> {
        Ok(Dispatched::Unhandled(event))
    }

    // The box breaks the cycle of the future type, because the child is a
    // level too. A level is a machine of both modes, so the call names the
    // mode of the child.
    async fn submachine_exit<'ctx, 'data: 'ctx>(
        &mut self,
        _state: &Leaf,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Never> {
        Box::pin(awaitable::exit::<Below, _, Awaitable>(self, context)).await
    }
}
