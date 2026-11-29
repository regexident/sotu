mod common;

use core::convert::Infallible;

use common::tree::{InnerLeaf, Input, Leaf, Node, Record, Tree, TreeState, TreeSuperstate};
use sotu::blocking::{IntoStateMachine, State, Superstate};
use sotu::private::{Dispatched, NodeOutcome, TransitionKind, composite_target};
use sotu::{Machine, Outcome, StateTarget, Target};

// MARK: Probe Machine

#[derive(Eq, PartialEq, Debug)]
struct Probe;

#[derive(Eq, PartialEq, Debug)]
enum ProbeState {
    Only,
}

impl Machine for Probe {
    type State = ProbeState;
    type ExitPoint = Infallible;

    fn initial() -> StateTarget<ProbeState> {
        ProbeState::Only.into()
    }
}

impl IntoStateMachine for Probe {
    type Event = ();
    type Context<'ctx, 'data: 'ctx> = ();
    type Superstate<'sub> = ();
}

impl State<Probe> for ProbeState {
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Probe,
        _event: &(),
        _context: &mut (),
    ) -> Outcome<ProbeState, Infallible> {
        Outcome::Handled
    }
}

// MARK: Superstate Defaults

#[test]
fn unit_superstate_defers_and_matches_itself() {
    assert_eq!(
        <() as Superstate<Probe>>::call_handler(&mut (), &mut Probe, &(), &mut ()),
        Outcome::Super
    );
    assert!(<() as Superstate<Probe>>::same_state(&(), &()));
    assert!(<() as Superstate<Probe>>::superstate(&mut ()).is_none());
}

#[test]
fn superstate_default_dispatch_calls_handler() {
    let mut tree = Tree::default();

    let dispatched =
        TreeSuperstate::A.__dispatch(&mut tree, Input::LocalFromA(InnerLeaf::A1), &mut ());

    assert_eq!(
        dispatched,
        Dispatched {
            outcome: NodeOutcome::Transition {
                target: StateTarget::from(TreeState::A1),
                kind: TransitionKind::Local,
                handler_offset: 0,
            },
            event: Input::LocalFromA(InnerLeaf::A1),
        }
    );
    assert_eq!(tree.trace, vec![Record::Handler(Node::A)]);
}

// MARK: State Defaults

#[test]
fn same_state_compares_variants_only() {
    assert!(TreeState::B1 { visits: 1 }.same_state(&TreeState::B1 { visits: 9 }));
    assert!(!TreeState::B1 { visits: 0 }.same_state(&TreeState::B2 { visits: 0 }));
}

#[test]
fn default_dispatch_calls_handler_and_returns_event() {
    let mut tree = Tree::default();

    let dispatched = TreeState::A1.__dispatch(&mut tree, Input::Go(Leaf::C), &mut ());

    assert_eq!(
        dispatched,
        Dispatched {
            outcome: NodeOutcome::Transition {
                target: StateTarget::from(TreeState::C),
                kind: TransitionKind::External,
                handler_offset: 0,
            },
            event: Input::Go(Leaf::C),
        }
    );
    assert_eq!(tree.trace, vec![Record::Handler(Node::A1)]);
}

#[test]
fn default_dispatch_maps_external_transition_with_zero_offset() {
    let mut tree = Tree::default();

    let dispatched = TreeState::C.__dispatch(&mut tree, Input::ExternalFromLeaf(Leaf::B2), &mut ());

    assert_eq!(
        dispatched,
        Dispatched {
            outcome: NodeOutcome::Transition {
                target: StateTarget::from(TreeState::B2 { visits: 0 }),
                kind: TransitionKind::External,
                handler_offset: 0,
            },
            event: Input::ExternalFromLeaf(Leaf::B2),
        }
    );
}

#[test]
fn default_is_addressed_accepts_every_event() {
    assert_eq!(
        TreeState::C.__is_addressed(Input::Finish),
        (true, Input::Finish)
    );
}

#[test]
fn default_internal_transition_hooks_do_nothing() {
    let mut tree = Tree::default();
    let mut source = TreeState::A1;
    let mut target = TreeState::C;

    assert_eq!(source.__internal_transition_nesting(&mut target, 1), 0);

    source.__before_internal_transition(&mut target, 1, 1, &mut tree, &mut ());
    source.__after_internal_transition(&mut target, 1, 1, &mut tree, &mut ());

    assert!(tree.trace.is_empty());
    assert_eq!(source, TreeState::A1);
    assert_eq!(target, TreeState::C);
}

// MARK: Node Outcome

#[test]
fn node_outcome_from_outcome_maps_every_variant() {
    assert_eq!(
        NodeOutcome::from(Outcome::<u8, u8>::Handled),
        NodeOutcome::Handled
    );
    assert_eq!(
        NodeOutcome::from(Outcome::<u8, u8>::Super),
        NodeOutcome::Super
    );
    assert_eq!(
        NodeOutcome::from(Outcome::<u8, u8>::Transition(1.into())),
        NodeOutcome::Transition {
            target: StateTarget::from(1),
            kind: TransitionKind::External,
            handler_offset: 0,
        }
    );
    assert_eq!(
        NodeOutcome::from(Outcome::<u8, u8>::LocalTransition(2.into())),
        NodeOutcome::Transition {
            target: StateTarget::from(2),
            kind: TransitionKind::Local,
            handler_offset: 0,
        }
    );
    assert_eq!(
        NodeOutcome::from(Outcome::<u8, u8>::Transition(Target::ExitPoint(3))),
        NodeOutcome::ExitPoint(3)
    );

    // A local transition to an exit point panics in debug builds.
    #[cfg(not(debug_assertions))]
    assert_eq!(
        NodeOutcome::from(Outcome::<u8, u8>::LocalTransition(Target::ExitPoint(4))),
        NodeOutcome::ExitPoint(4)
    );
}

#[test]
fn map_state_maps_only_targets() {
    assert_eq!(
        NodeOutcome::<u8, u8>::Transition {
            target: composite_target(2, 1),
            kind: TransitionKind::External,
            handler_offset: 3,
        }
        .map_state(u16::from),
        NodeOutcome::Transition {
            target: composite_target(2u16, 1),
            kind: TransitionKind::External,
            handler_offset: 3,
        }
    );
    assert_eq!(
        NodeOutcome::<u8, u8>::DeferToMount { mount_offset: 4 }.map_state(u16::from),
        NodeOutcome::DeferToMount { mount_offset: 4 }
    );
    assert_eq!(
        NodeOutcome::<u8, u8>::ExitPoint(5).map_state(u16::from),
        NodeOutcome::ExitPoint(5)
    );
    assert_eq!(
        NodeOutcome::<u8, u8>::Handled.map_state(u16::from),
        NodeOutcome::Handled
    );
    assert_eq!(
        NodeOutcome::<u8, u8>::Super.map_state(u16::from),
        NodeOutcome::Super
    );
}

#[test]
fn with_handler_offset_sets_only_transition_offsets() {
    assert_eq!(
        NodeOutcome::<u8, u8>::Transition {
            target: StateTarget::from(1),
            kind: TransitionKind::Local,
            handler_offset: 5,
        }
        .with_handler_offset(2),
        NodeOutcome::Transition {
            target: StateTarget::from(1),
            kind: TransitionKind::Local,
            handler_offset: 2,
        }
    );
    assert_eq!(
        NodeOutcome::<u8, u8>::ExitPoint(7).with_handler_offset(2),
        NodeOutcome::ExitPoint(7)
    );
    assert_eq!(
        NodeOutcome::<u8, u8>::Handled.with_handler_offset(2),
        NodeOutcome::Handled
    );
}
