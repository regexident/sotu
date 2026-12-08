#![cfg(feature = "async")]

mod common;

use common::interrupt::poll_then_drop;
use common::pending_once::pending_once;
use common::trace;
use futures::executor::block_on;
use sotu::awaitable::{
    InitializedStateMachine, IntoStateMachine, IntoStateMachineExt, State, Superstate,
};
use sotu::{Machine, Outcome, StateTarget, Target};

// MARK: Fixture

/// A machine with the top-level leaf `Start` and the leaf `Leaf` inside the
/// superstate `Middle`, which lies inside the superstate `Outer`. Every
/// initial transition has a traced effect.
///
/// With `COMPOSITE_INITIAL` the machine starts in the composite `Outer`
/// instead of the leaf `Start`.
struct Lamp<const COMPOSITE_INITIAL: bool = false>;

#[derive(Eq, PartialEq, Debug)]
enum LampState {
    Start,
    Leaf,
}

#[derive(Eq, PartialEq)]
enum LampSuperstate {
    Outer,
    Middle,
}

enum Boot {
    Machine,
    Outer,
    Middle,
    Moved,
}

enum Input {
    GoOuter,
    TargetMiddle,
    GoLeaf,
    Stop,
    Ignore,
}

/// Return a target that names the composite at `depth` and ends in `Leaf`.
fn composite<const COMPOSITE_INITIAL: bool>(depth: usize) -> StateTarget<Lamp<COMPOSITE_INITIAL>> {
    // Hand-written machines have no public constructor for a composite target.
    // Generated machines build such targets through their superstate
    // constructors.
    sotu::private::composite_target(LampState::Leaf, depth)
}

impl<const COMPOSITE_INITIAL: bool> Machine for Lamp<COMPOSITE_INITIAL> {
    type State = LampState;
    type ExitPoint = core::convert::Infallible;
    type Effect = Boot;
    type Mounts = ();

    fn initial() -> StateTarget<Self> {
        if COMPOSITE_INITIAL {
            composite(1)
        } else {
            StateTarget::new(LampState::Start)
        }
    }

    fn initial_effect() -> Option<Boot> {
        Some(Boot::Machine)
    }
}

impl<const COMPOSITE_INITIAL: bool> IntoStateMachine for Lamp<COMPOSITE_INITIAL> {
    type Event = Input;
    type Context<'ctx, 'data: 'ctx> = ();
    type Superstate<'sub> = LampSuperstate;

    async fn call_effect<'ctx, 'data: 'ctx>(&mut self, effect: &Boot, _context: &mut ()) {
        trace::record(match effect {
            Boot::Machine => "machine initial effect",
            Boot::Outer => "outer initial effect",
            Boot::Middle => "middle initial effect",
            Boot::Moved => "effect moved",
        });
        // Recording precedes the only await point, so a future dropped after
        // one poll stops inside an effect that has started.
        pending_once().await;
    }
}

impl<const COMPOSITE_INITIAL: bool> State<Lamp<COMPOSITE_INITIAL>> for LampState {
    async fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Lamp<COMPOSITE_INITIAL>,
        event: &Input,
        _context: &mut (),
    ) -> Outcome<Lamp<COMPOSITE_INITIAL>> {
        if *self != LampState::Start {
            return Outcome::Handled;
        }

        let target = match event {
            Input::GoOuter => composite(1).into(),
            Input::TargetMiddle => composite(2).into(),
            Input::GoLeaf => StateTarget::new(LampState::Leaf).into(),
            Input::Stop => Target::Terminate,
            Input::Ignore => return Outcome::Handled,
        };

        Outcome::Transition(target, Boot::Moved)
    }

    async fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Lamp<COMPOSITE_INITIAL>,
        _context: &mut (),
    ) {
        trace::record(match self {
            LampState::Start => "enter start",
            LampState::Leaf => "enter leaf",
        });
    }

    async fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Lamp<COMPOSITE_INITIAL>,
        _context: &mut (),
    ) {
        trace::record(match self {
            LampState::Start => "exit start",
            LampState::Leaf => "exit leaf",
        });
    }

    fn superstate(&mut self) -> Option<LampSuperstate> {
        match self {
            LampState::Start => None,
            LampState::Leaf => Some(LampSuperstate::Middle),
        }
    }
}

impl<const COMPOSITE_INITIAL: bool> Superstate<Lamp<COMPOSITE_INITIAL>> for LampSuperstate {
    async fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Lamp<COMPOSITE_INITIAL>,
        _event: &Input,
        _context: &mut (),
    ) -> Outcome<Lamp<COMPOSITE_INITIAL>> {
        Outcome::Super
    }

    async fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Lamp<COMPOSITE_INITIAL>,
        _context: &mut (),
    ) {
        trace::record(match self {
            LampSuperstate::Outer => "enter outer",
            LampSuperstate::Middle => "enter middle",
        });
    }

    async fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Lamp<COMPOSITE_INITIAL>,
        _context: &mut (),
    ) {
        trace::record(match self {
            LampSuperstate::Outer => "exit outer",
            LampSuperstate::Middle => "exit middle",
        });
    }

    fn initial_effect(&self) -> Option<Boot> {
        Some(match self {
            LampSuperstate::Outer => Boot::Outer,
            LampSuperstate::Middle => Boot::Middle,
        })
    }

    fn superstate(self) -> Option<LampSuperstate> {
        match self {
            LampSuperstate::Outer => None,
            LampSuperstate::Middle => Some(LampSuperstate::Outer),
        }
    }

    fn same_state(&self, other: &LampSuperstate) -> bool {
        self == other
    }
}

// MARK: Helpers

/// Return a machine initialized in `Start`, with an empty trace.
fn started() -> InitializedStateMachine<Lamp> {
    let lamp: Lamp = Lamp;
    let machine = block_on(lamp.uninitialized_state_machine().init(&mut ()));

    trace::take();

    machine
}

// MARK: Transitions

#[test]
fn composite_target_runs_initial_effects_below_its_vertex() {
    let mut machine = started();

    block_on(machine.handle(Input::GoOuter, &mut ()));

    assert_eq!(
        trace::take(),
        [
            "exit start",
            "effect moved",
            "enter outer",
            "outer initial effect",
            "enter middle",
            "middle initial effect",
            "enter leaf",
        ]
    );
}

#[test]
fn composite_above_the_target_vertex_runs_no_initial_effect() {
    let mut machine = started();

    block_on(machine.handle(Input::TargetMiddle, &mut ()));

    assert_eq!(
        trace::take(),
        [
            "exit start",
            "effect moved",
            "enter outer",
            "enter middle",
            "middle initial effect",
            "enter leaf",
        ]
    );
}

#[test]
fn leaf_target_runs_no_initial_effect() {
    let mut machine = started();

    block_on(machine.handle(Input::GoLeaf, &mut ()));

    assert_eq!(
        trace::take(),
        [
            "exit start",
            "effect moved",
            "enter outer",
            "enter middle",
            "enter leaf",
        ]
    );
}

// MARK: Initialization

#[test]
fn initialization_and_restart_run_the_machine_initial_effect_first() {
    let lamp: Lamp = Lamp;
    let mut machine = block_on(lamp.uninitialized_state_machine().init(&mut ()));

    assert_eq!(trace::take(), ["machine initial effect", "enter start"]);

    block_on(machine.handle(Input::Stop, &mut ()));

    assert_eq!(trace::take(), ["effect moved"]);

    block_on(machine.restart(&mut ()));

    assert_eq!(trace::take(), ["machine initial effect", "enter start"]);
}

// MARK: Resumption

#[test]
fn dropped_initial_effect_is_evaluated_again() {
    let mut machine = started();

    // The first poll stops inside the effect of the transition, and the second
    // one inside the initial effect of `Outer`.
    assert!(!poll_then_drop(machine.handle(Input::GoOuter, &mut ()), 2));

    block_on(machine.handle(Input::Ignore, &mut ()));

    assert_eq!(
        trace::take(),
        [
            "exit start",
            "effect moved",
            "enter outer",
            "outer initial effect",
            "outer initial effect",
            "enter middle",
            "middle initial effect",
            "enter leaf",
        ]
    );
}

#[test]
fn dropped_initialization_evaluates_initial_effects_again() {
    let mut machine = Lamp::<true>.state_machine();

    // The first poll stops inside the initial effect of the machine.
    assert!(!poll_then_drop(machine.init(&mut ()), 1));
    // The first poll stops inside that effect again, and the second one inside
    // the initial effect of `Outer`.
    assert!(!poll_then_drop(machine.init(&mut ()), 2));

    block_on(machine.init(&mut ()));

    assert_eq!(
        trace::take(),
        [
            "machine initial effect",
            "machine initial effect",
            "enter outer",
            "outer initial effect",
            "outer initial effect",
            "enter middle",
            "middle initial effect",
            "enter leaf",
        ]
    );
}

#[test]
fn resume_completes_interrupted_restart() {
    let mut machine = started();

    block_on(machine.handle(Input::Stop, &mut ()));
    trace::take();

    // The first poll stops inside the initial effect of the machine.
    assert!(!poll_then_drop(machine.restart(&mut ()), 1));
    assert!(machine.is_pending());
    assert!(!machine.is_terminated());
    assert_eq!(machine.state(), &LampState::Start);

    assert_eq!(block_on(machine.resume(&mut ())), None);

    assert!(!machine.is_pending());
    assert!(!machine.is_terminated());
    assert_eq!(
        trace::take(),
        [
            "machine initial effect",
            "machine initial effect",
            "enter start"
        ]
    );
    assert_eq!(machine.state(), &LampState::Start);
}

#[test]
fn resume_completes_interrupted_lazy_initialization() {
    let mut machine = Lamp::<true>.state_machine();

    // The first poll stops inside the initial effect of the machine.
    assert!(!poll_then_drop(machine.init(&mut ()), 1));
    assert!(machine.is_pending());
    assert_eq!(machine.state(), &LampState::Leaf);

    assert_eq!(block_on(machine.resume(&mut ())), None);

    assert!(!machine.is_pending());
    assert_eq!(
        trace::take(),
        [
            "machine initial effect",
            "machine initial effect",
            "enter outer",
            "outer initial effect",
            "enter middle",
            "middle initial effect",
            "enter leaf",
        ]
    );

    // The completed initialization counts as done, so `init` runs nothing.
    block_on(machine.init(&mut ()));

    assert_eq!(trace::take(), Vec::<&str>::new());
}
