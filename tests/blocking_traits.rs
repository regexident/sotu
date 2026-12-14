mod common;

use core::convert::Infallible;

use common::bytes::Bytes;
use common::tree::{InnerLeaf, Input, Leaf, Node, Record, Tree, TreeState, TreeSuperstate};
use sotu::blocking::{IntoStateMachine, State, Superstate};
use sotu::private::{Dispatched, NodeOutcome, TransitionKind, TransitionPhase};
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
    type Event = ();
    type ExitPoint = Infallible;
    type Effect = ();
    type Mounts = ();

    fn initial() -> StateTarget<Self> {
        ProbeState::Only.into()
    }
}

impl From<ProbeState> for StateTarget<Probe> {
    fn from(leaf: ProbeState) -> Self {
        StateTarget::new(leaf)
    }
}

impl From<ProbeState> for Target<Probe> {
    fn from(leaf: ProbeState) -> Self {
        Target::State(StateTarget::new(leaf))
    }
}

impl IntoStateMachine for Probe {
    type Context<'ctx, 'data: 'ctx> = ();
    type Superstate<'sub> = ();
}

impl State<Probe> for ProbeState {
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Probe,
        _event: &(),
        _context: &mut (),
    ) -> Outcome<Probe> {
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
                target: StateTarget::new(TreeState::A1),
                kind: TransitionKind::Local,
                handler_offset: 0,
                exits: Some(()),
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
                target: StateTarget::new(TreeState::C),
                kind: TransitionKind::External,
                handler_offset: 0,
                exits: Some(()),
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
                target: StateTarget::new(TreeState::B2 { visits: 0 }),
                kind: TransitionKind::External,
                handler_offset: 0,
                exits: Some(()),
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

    source.__internal_transition_hook(
        &mut target,
        1,
        1,
        TransitionPhase::Before,
        &mut tree,
        &mut (),
    );
    source.__internal_transition_hook(
        &mut target,
        1,
        1,
        TransitionPhase::After,
        &mut tree,
        &mut (),
    );

    assert!(tree.trace.is_empty());
    assert_eq!(source, TreeState::A1);
    assert_eq!(target, TreeState::C);
}

// MARK: Node Outcome

#[test]
fn node_outcome_from_outcome_maps_every_variant() {
    assert_eq!(
        NodeOutcome::from(Outcome::<Bytes>::Handled),
        NodeOutcome::Handled
    );
    assert_eq!(
        NodeOutcome::from(Outcome::<Bytes>::Super),
        NodeOutcome::Super
    );
    assert_eq!(
        NodeOutcome::from(Outcome::<Bytes>::Transition(StateTarget::new(1).into(), ())),
        NodeOutcome::Transition {
            target: StateTarget::new(1),
            kind: TransitionKind::External,
            handler_offset: 0,
            exits: Some(()),
        }
    );
    assert_eq!(
        NodeOutcome::from(Outcome::<Bytes>::LocalTransition(
            StateTarget::new(2).into(),
            ()
        )),
        NodeOutcome::Transition {
            target: StateTarget::new(2),
            kind: TransitionKind::Local,
            handler_offset: 0,
            exits: Some(()),
        }
    );
    assert_eq!(
        NodeOutcome::from(Outcome::<Bytes>::Transition(Target::ExitPoint(3), ())),
        NodeOutcome::ExitPoint(3, Some(()))
    );

    // A local transition to an exit point panics in debug builds.
    #[cfg(not(debug_assertions))]
    assert_eq!(
        NodeOutcome::from(Outcome::<Bytes>::LocalTransition(Target::ExitPoint(4), ())),
        NodeOutcome::ExitPoint(4, Some(()))
    );
}

#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "completion function returned `Super`")]
fn completion_super_panics_in_debug_builds() {
    let _ = NodeOutcome::<Bytes>::from_completion(Outcome::Super);
}

#[cfg(not(debug_assertions))]
#[test]
fn completion_super_is_handled_in_release_builds() {
    assert_eq!(
        NodeOutcome::<Bytes>::from_completion(Outcome::Super),
        NodeOutcome::Handled
    );
}

#[test]
fn completion_transition_converts_like_a_handler_outcome() {
    assert_eq!(
        NodeOutcome::<Bytes>::from_completion(Outcome::Transition(
            Target::State(StateTarget::new(2)),
            ()
        )),
        NodeOutcome::Transition {
            target: StateTarget::new(2),
            kind: TransitionKind::External,
            handler_offset: 0,
            exits: Some(()),
        }
    );
}

#[test]
fn with_handler_offset_sets_only_transition_and_termination_offsets() {
    assert_eq!(
        NodeOutcome::<Bytes>::Transition {
            target: StateTarget::new(1),
            kind: TransitionKind::Local,
            handler_offset: 5,
            exits: Some(()),
        }
        .with_handler_offset(2),
        NodeOutcome::Transition {
            target: StateTarget::new(1),
            kind: TransitionKind::Local,
            handler_offset: 2,
            exits: Some(()),
        }
    );
    assert_eq!(
        NodeOutcome::<Bytes>::Terminate {
            exits: Some(()),
            handler_offset: None,
        }
        .with_handler_offset(2),
        NodeOutcome::Terminate {
            exits: Some(()),
            handler_offset: Some(2),
        }
    );
    assert_eq!(
        NodeOutcome::<Bytes>::ExitPoint(7, Some(())).with_handler_offset(2),
        NodeOutcome::ExitPoint(7, Some(()))
    );
    assert_eq!(
        NodeOutcome::<Bytes>::Handled.with_handler_offset(2),
        NodeOutcome::Handled
    );
}
