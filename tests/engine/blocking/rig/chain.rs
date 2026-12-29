//! The behaviors of the machine of the drop order scenarios.

use sotu::blocking::Behavior;
use sotu::submachine::blocking::{self, Binding};
use sotu::submachine::{DispatchFailure, Dispatched};
use sotu::{Never, Outcome, Submachine, Target};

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
    fn state_event(
        &mut self,
        state: &mut Leaf,
        _event: &(),
        _context: &mut (),
    ) -> Result<Outcome<Self>, Never> {
        Ok(match state {
            Leaf::Nested(_) if self.leaves => Outcome::Transition(Target::exit(ChainExit::Out)),
            _ => Outcome::Unhandled,
        })
    }

    fn composite_event(
        &mut self,
        composite: Never,
        _event: &(),
        _context: &mut (),
    ) -> Result<Outcome<Self>, Never> {
        match composite {}
    }

    fn effect(&mut self, effect: Never, _context: &mut ()) -> Result<(), Never> {
        match effect {}
    }

    fn choice(&mut self, choice: Never, _context: &mut ()) -> Result<Target<Self>, Never> {
        match choice {}
    }

    // No level offers an event to its child.
    fn submachine_dispatch(
        &mut self,
        _state: &Leaf,
        event: (),
        _context: &mut (),
    ) -> Result<Dispatched<Self>, DispatchFailure<Self>> {
        Ok(Dispatched::Unhandled(event))
    }

    fn submachine_exit(&mut self, _state: &Leaf, context: &mut ()) -> Result<(), Never> {
        blocking::exit::<Below, _>(self, context)
    }
}
