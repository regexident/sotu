//! Tests of the default continuation of a binding.
//!
//! A binding whose child has exit points must define `exit_point`. A binding
//! that does not define it keeps the default function. A debug build asserts if
//! the engine asks that function for a target. A release build returns the
//! terminate target.

use crate::submachine::{awaitable, blocking};
#[cfg(not(debug_assertions))]
use crate::target::Vertex;
use crate::{EventMap, Machine, Never, Outcome, StateKind, StateNode, Submachine, Target};

// MARK: Machines

/// The exit point of the child.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
enum GuestExit {
    Out,
}

/// The only state of the two machines.
#[derive(Eq, PartialEq, Debug)]
struct Only;

impl<M: Machine<State = Only, CompositeState = Never>> StateNode<M> for Only {
    fn parent(&self) -> Option<Never> {
        None
    }

    fn kind(&self) -> StateKind {
        StateKind::Simple
    }
}

/// A child with the exit point [`GuestExit::Out`].
#[derive(Default, Debug)]
struct Guest;

impl Machine for Guest {
    type State = Only;
    type CompositeState = Never;
    type Choice = Never;
    type SubmachineEntry = Never;
    type History = ();
    type Event = ();
    type Context<'ctx, 'data: 'ctx> = ();
    type Effect = Never;
    type Error = Never;
    type EntryPoint = Never;
    type ExitPoint = GuestExit;

    fn initial() -> Target<Self> {
        Target::state(Only)
    }

    fn entry_point(entry_point: Never) -> Target<Self> {
        match entry_point {}
    }

    fn choice_parent(choice: &Never) -> Option<Never> {
        match *choice {}
    }
}

/// A parent that has a field for the child.
#[derive(Default, Debug)]
struct Host {
    guest: Submachine<Guest>,
}

impl Machine for Host {
    type State = Only;
    type CompositeState = Never;
    type Choice = Never;
    type SubmachineEntry = Never;
    type History = ();
    type Event = ();
    type Context<'ctx, 'data: 'ctx> = ();
    type Effect = Never;
    type Error = Never;
    type EntryPoint = Never;
    type ExitPoint = Never;

    fn initial() -> Target<Self> {
        Target::state(Only)
    }

    fn entry_point(entry_point: Never) -> Target<Self> {
        match entry_point {}
    }

    fn choice_parent(choice: &Never) -> Option<Never> {
        match *choice {}
    }
}

/// Implements the blocking behavior of a machine that never selects a
/// transition.
macro_rules! blocking_behavior {
    ($machine:ty) => {
        impl crate::blocking::Behavior for $machine {
            fn state_event(
                &mut self,
                _state: &mut Only,
                _event: &(),
                _context: &mut (),
            ) -> Result<Outcome<Self>, Never> {
                Ok(Outcome::Unhandled)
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
        }
    };
}

blocking_behavior!(Guest);
blocking_behavior!(Host);

impl crate::awaitable::Behavior for Host {
    async fn state_event<'ctx, 'data: 'ctx>(
        &mut self,
        _state: &mut Only,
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

// MARK: Binding without a continuation

/// Passes each event through unchanged.
struct Same;

impl EventMap<(), ()> for Same {
    fn project(event: ()) -> Result<(), ()> {
        Ok(event)
    }

    fn embed(event: ()) {
        event
    }
}

/// A binding that has the required functions and no `exit_point`.
struct Unmapped;

impl blocking::Binding<Host> for Unmapped {
    type Child = Guest;
    type Events = Same;

    fn submachine(parent: &Host) -> &Submachine<Guest> {
        &parent.guest
    }

    fn submachine_mut(parent: &mut Host) -> &mut Submachine<Guest> {
        &mut parent.guest
    }

    fn context<'a, 'ctx, 'data: 'ctx>(context: &'a mut ()) -> &'a mut () {
        context
    }
}

impl awaitable::Binding<Host> for Unmapped {
    type Child = Guest;
    type Events = Same;

    fn submachine(parent: &Host) -> &Submachine<Guest> {
        &parent.guest
    }

    fn submachine_mut(parent: &mut Host) -> &mut Submachine<Guest> {
        &mut parent.guest
    }

    fn context<'a, 'ctx, 'data: 'ctx>(context: &'a mut ()) -> &'a mut () {
        context
    }
}

// MARK: Debug build

#[cfg(debug_assertions)]
#[test]
#[should_panic(
    expected = "a submachine state whose child has exit points needs the function `exit_point`"
)]
fn a_blocking_binding_without_exit_point_asserts_in_a_debug_build() {
    let _ = <Unmapped as blocking::Binding<Host>>::exit_point(GuestExit::Out);
}

#[cfg(debug_assertions)]
#[test]
#[should_panic(
    expected = "a submachine state whose child has exit points needs the function `exit_point`"
)]
fn an_awaitable_binding_without_exit_point_asserts_in_a_debug_build() {
    let _ = <Unmapped as awaitable::Binding<Host>>::exit_point(GuestExit::Out);
}

// MARK: Release build

#[cfg(not(debug_assertions))]
#[test]
fn a_blocking_binding_without_exit_point_gives_a_terminate_target_in_a_release_build() {
    let target = <Unmapped as blocking::Binding<Host>>::exit_point(GuestExit::Out);

    assert!(matches!(target.vertex(), Vertex::Terminate));
    assert!(target.effect().is_none());
}

#[cfg(not(debug_assertions))]
#[test]
fn an_awaitable_binding_without_exit_point_gives_a_terminate_target_in_a_release_build() {
    let target = <Unmapped as awaitable::Binding<Host>>::exit_point(GuestExit::Out);

    assert!(matches!(target.vertex(), Vertex::Terminate));
    assert!(target.effect().is_none());
}
