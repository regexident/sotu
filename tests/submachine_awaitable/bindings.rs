//! The bindings of the two submachine states of the awaitable parent.
//!
//! The entry and the exit behavior of each submachine state write their trace
//! entry and then suspend once.

use sotu::submachine::awaitable::Binding;
use sotu::{Machine, Probe, Submachine};

use super::child::{self, Child};
use super::parent::{Error, MapB, Parent, State};
use crate::pending::suspend;

type Trace = Vec<&'static str>;

pub struct DockA;

impl Binding<Parent> for DockA {
    type Child = Child;
    type Events = Probe;

    fn submachine(parent: &Parent) -> &Submachine<Child> {
        &parent.dock_a
    }

    fn submachine_mut(parent: &mut Parent) -> &mut Submachine<Child> {
        &mut parent.dock_a
    }

    fn context<'a, 'ctx, 'data: 'ctx>(context: &'a mut Trace) -> &'a mut Trace {
        context
    }

    fn state(leaf: child::State) -> State {
        State::DockA(Some(leaf))
    }

    fn leaf(state: State) -> Option<child::State> {
        match state {
            State::DockA(leaf) => leaf,
            State::Idle | State::Held | State::DockB(_) => None,
        }
    }

    async fn entry<'ctx, 'data: 'ctx>(
        _parent: &mut Parent,
        context: &mut <Parent as Machine>::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        context.push("a.entry");
        suspend().await;

        Ok(())
    }

    async fn exit<'ctx, 'data: 'ctx>(
        _parent: &mut Parent,
        context: &mut <Parent as Machine>::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        context.push("a.exit");
        suspend().await;

        Ok(())
    }
}

pub struct DockB;

impl Binding<Parent> for DockB {
    type Child = Child;
    type Events = MapB;

    fn submachine(parent: &Parent) -> &Submachine<Child> {
        &parent.dock_b
    }

    fn submachine_mut(parent: &mut Parent) -> &mut Submachine<Child> {
        &mut parent.dock_b
    }

    fn context<'a, 'ctx, 'data: 'ctx>(context: &'a mut Trace) -> &'a mut Trace {
        context
    }

    fn state(leaf: child::State) -> State {
        State::DockB(Some(leaf))
    }

    fn leaf(state: State) -> Option<child::State> {
        match state {
            State::DockB(leaf) => leaf,
            State::Idle | State::Held | State::DockA(_) => None,
        }
    }

    async fn entry<'ctx, 'data: 'ctx>(
        _parent: &mut Parent,
        context: &mut <Parent as Machine>::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        context.push("b.entry");
        suspend().await;

        Ok(())
    }

    async fn exit<'ctx, 'data: 'ctx>(
        _parent: &mut Parent,
        context: &mut <Parent as Machine>::Context<'ctx, 'data>,
    ) -> Result<(), Error> {
        context.push("b.exit");
        suspend().await;

        Ok(())
    }
}
