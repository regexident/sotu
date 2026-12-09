#![cfg(feature = "async")]

use core::convert::Infallible;

use futures::executor::block_on;

use sotu::StateOrSuperstate;
use sotu::awaitable::{IntoStateMachine, State, StateExt, Superstate};
use sotu::prelude::{Machine, Outcome, StateTarget};

// MARK: Shelf Machine

// Both leaves are final: `Stored` sits inside `Rack` and `Gone` is top-level.
// Every node records its hooks and handler, so a trace shows exactly which
// nodes dispatch visited.

struct Shelf {
    trace: Vec<&'static str>,
}

enum Slot {
    Stored,
    Gone,
}

enum ShelfSuperstate {
    Rack,
}

impl Machine for Shelf {
    type State = Slot;
    type ExitPoint = Infallible;
    type Effect = ();
    type Mounts = ();

    fn initial() -> StateTarget<Self> {
        StateTarget::new(Slot::Stored)
    }
}

impl IntoStateMachine for Shelf {
    type Event = ();
    type Context<'ctx, 'data: 'ctx> = ();
    type Superstate<'sub> = ShelfSuperstate;

    async fn before_dispatch<'ctx, 'data: 'ctx>(
        &mut self,
        node: StateOrSuperstate<'_, Self::State, Self::Superstate<'_>>,
        _event: &(),
        _context: &mut (),
    ) {
        let record = match node {
            StateOrSuperstate::State(Slot::Stored) => "before stored",
            StateOrSuperstate::State(Slot::Gone) => "before gone",
            StateOrSuperstate::Superstate(ShelfSuperstate::Rack) => "before rack",
        };

        self.trace.push(record);
    }

    async fn after_dispatch<'ctx, 'data: 'ctx>(
        &mut self,
        node: StateOrSuperstate<'_, Self::State, Self::Superstate<'_>>,
        _event: &(),
        _context: &mut (),
    ) {
        let record = match node {
            StateOrSuperstate::State(Slot::Stored) => "after stored",
            StateOrSuperstate::State(Slot::Gone) => "after gone",
            StateOrSuperstate::Superstate(ShelfSuperstate::Rack) => "after rack",
        };

        self.trace.push(record);
    }
}

impl State<Shelf> for Slot {
    async fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Shelf,
        _event: &(),
        _context: &mut (),
    ) -> Outcome<Shelf> {
        let record = match self {
            Slot::Stored => "handler stored",
            Slot::Gone => "handler gone",
        };

        shared_storage.trace.push(record);

        Outcome::Handled
    }

    fn superstate(&mut self) -> Option<ShelfSuperstate> {
        match self {
            Slot::Stored => Some(ShelfSuperstate::Rack),
            Slot::Gone => None,
        }
    }

    fn is_final(&self) -> bool {
        true
    }
}

impl Superstate<Shelf> for ShelfSuperstate {
    async fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Shelf,
        _event: &(),
        _context: &mut (),
    ) -> Outcome<Shelf> {
        shared_storage.trace.push("handler rack");

        Outcome::Handled
    }

    fn same_state(&self, _other: &ShelfSuperstate) -> bool {
        true
    }
}

// MARK: Dispatch

#[test]
fn dispatch_from_a_final_leaf_starts_at_its_superstate() {
    let mut shelf = Shelf { trace: Vec::new() };

    let decision = block_on(Slot::Stored.handle(&mut shelf, (), &mut ()));

    assert_eq!(decision.handler_depth(), 1);
    assert!(decision.target().is_none());
    assert_eq!(shelf.trace, ["before rack", "handler rack", "after rack"]);
}

#[test]
fn dispatch_from_a_top_level_final_leaf_drops_the_event() {
    let mut shelf = Shelf { trace: Vec::new() };

    let decision = block_on(Slot::Gone.handle(&mut shelf, (), &mut ()));

    assert_eq!(decision.handler_depth(), 0);
    assert!(decision.target().is_none());
    assert_eq!(shelf.trace, Vec::<&str>::new());
}
