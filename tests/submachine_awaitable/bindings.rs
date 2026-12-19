//! The bindings of the two submachine states of the awaitable parent.
//!
//! The entry and the exit behavior of each submachine state write their trace
//! entry and then suspend once.

use sotu::submachine::awaitable::Binding;
use sotu::{Machine, Probe, Submachine};

use super::child::Child;
use super::parent::{Error, MapB, Parent};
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
