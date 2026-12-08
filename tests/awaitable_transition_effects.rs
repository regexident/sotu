#![cfg(feature = "async")]

mod common;

use common::interrupt::poll_then_drop;
use common::pending_once::pending_once;
use common::trace;
use futures::executor::block_on;
use sotu::awaitable::{
    InitializedStateMachine, IntoStateMachine, IntoStateMachineExt, State, Superstate,
};
use sotu::{Machine, Outcome, StateTarget, Target, Termination};

// MARK: Fixture

/// A machine with the leaves `Left` and `Right` inside the superstate `Group`
/// and the top-level leaf `Outside`, whose steps are all traced.
struct Probe;

#[derive(Debug, PartialEq, Eq)]
enum ProbeState {
    Left,
    Right,
    Outside,
}

enum ProbeSuperstate {
    Group,
}

#[derive(Debug, PartialEq, Eq)]
enum Note {
    Move,
    Out,
    Leave,
    Stop,
}

#[derive(Debug, PartialEq, Eq)]
enum Done {
    Finished,
}

enum Input {
    Move,
    Out,
    Leave,
    Stop,
    #[expect(dead_code, reason = "no awaitable test sends this event")]
    LocalStop,
    Stay,
}

impl Machine for Probe {
    type State = ProbeState;
    type ExitPoint = Done;
    type Effect = Note;
    type Mounts = ();

    fn initial() -> StateTarget<Self> {
        StateTarget::new(ProbeState::Left)
    }
}

impl IntoStateMachine for Probe {
    type Event = Input;
    type Context<'ctx, 'data: 'ctx> = ();
    type Superstate<'sub> = ProbeSuperstate;

    async fn before_transition<'ctx, 'data: 'ctx>(
        &mut self,
        _source: &ProbeState,
        _target: &ProbeState,
        _context: &mut (),
    ) {
        trace::record("before transition");
    }

    async fn after_transition<'ctx, 'data: 'ctx>(
        &mut self,
        _source: &ProbeState,
        _target: &ProbeState,
        _context: &mut (),
    ) {
        trace::record("after transition");
    }

    async fn call_effect<'ctx, 'data: 'ctx>(&mut self, effect: &Note, _context: &mut ()) {
        trace::record(match effect {
            Note::Move => "effect move",
            Note::Out => "effect out",
            Note::Leave => "effect leave",
            Note::Stop => "effect stop",
        });
        // Recording precedes the only await point, so a future dropped after
        // one poll stops inside an effect that has started.
        pending_once().await;
    }
}

impl State<Probe> for ProbeState {
    async fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Probe,
        event: &Input,
        _context: &mut (),
    ) -> Outcome<Probe> {
        if *self != ProbeState::Left {
            return Outcome::Handled;
        }

        match event {
            Input::Move => {
                Outcome::Transition(StateTarget::new(ProbeState::Right).into(), Note::Move)
            }
            Input::Out => {
                Outcome::Transition(StateTarget::new(ProbeState::Outside).into(), Note::Out)
            }
            Input::Leave => Outcome::Transition(Target::ExitPoint(Done::Finished), Note::Leave),
            Input::Stop => Outcome::Transition(Target::Terminate, Note::Stop),
            Input::LocalStop => Outcome::LocalTransition(Target::Terminate, Note::Stop),
            Input::Stay => Outcome::Handled,
        }
    }

    async fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Probe,
        _context: &mut (),
    ) {
        trace::record(match self {
            ProbeState::Left => "enter left",
            ProbeState::Right => "enter right",
            ProbeState::Outside => "enter outside",
        });
    }

    async fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Probe,
        _context: &mut (),
    ) {
        trace::record(match self {
            ProbeState::Left => "exit left",
            ProbeState::Right => "exit right",
            ProbeState::Outside => "exit outside",
        });
    }

    fn superstate(&mut self) -> Option<ProbeSuperstate> {
        match self {
            ProbeState::Left | ProbeState::Right => Some(ProbeSuperstate::Group),
            ProbeState::Outside => None,
        }
    }
}

impl Superstate<Probe> for ProbeSuperstate {
    async fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Probe,
        _event: &Input,
        _context: &mut (),
    ) -> Outcome<Probe> {
        Outcome::Super
    }

    async fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Probe,
        _context: &mut (),
    ) {
        trace::record("enter group");
    }

    async fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Probe,
        _context: &mut (),
    ) {
        trace::record("exit group");
    }

    fn same_state(&self, _other: &ProbeSuperstate) -> bool {
        true
    }
}

/// Return an initialized machine in `Left` with an empty trace.
fn initialized_probe() -> InitializedStateMachine<Probe> {
    let machine = block_on(Probe.uninitialized_state_machine().init(&mut ()));

    trace::take();

    machine
}

// MARK: Effect Order

#[test]
fn effect_runs_between_exit_and_entry_of_siblings() {
    let mut machine = initialized_probe();

    block_on(machine.handle(Input::Move, &mut ()));

    assert_eq!(
        trace::take(),
        [
            "before transition",
            "exit left",
            "effect move",
            "enter right",
            "after transition",
        ]
    );
    assert_eq!(machine.state(), &ProbeState::Right);
}

#[test]
fn effect_runs_after_the_whole_exit_set() {
    let mut machine = initialized_probe();

    block_on(machine.handle(Input::Out, &mut ()));

    assert_eq!(
        trace::take(),
        [
            "before transition",
            "exit left",
            "exit group",
            "effect out",
            "enter outside",
            "after transition",
        ]
    );
}

#[test]
fn root_exit_point_runs_effect_after_every_exit_action() {
    let mut machine = initialized_probe();

    assert_eq!(
        block_on(machine.handle(Input::Leave, &mut ())),
        Some(&Termination::Exited(Done::Finished))
    );
    assert_eq!(trace::take(), ["exit left", "exit group", "effect leave"]);
}

// MARK: Terminate Pseudostate

#[test]
fn terminate_runs_its_effect_without_exit_actions_or_hooks() {
    let mut machine = initialized_probe();

    assert_eq!(
        block_on(machine.handle(Input::Stop, &mut ())),
        Some(&Termination::Terminated)
    );
    assert_eq!(trace::take(), ["effect stop"]);
}

// MARK: Resumption

#[test]
fn dropped_effect_runs_again_without_repeating_hooks_or_exits() {
    let mut machine = initialized_probe();

    assert!(!poll_then_drop(machine.handle(Input::Move, &mut ()), 1));

    block_on(machine.handle(Input::Stay, &mut ()));

    assert_eq!(
        trace::take(),
        [
            "before transition",
            "exit left",
            "effect move",
            "effect move",
            "enter right",
            "after transition",
        ]
    );
    assert_eq!(machine.state(), &ProbeState::Right);
}

#[test]
fn dropped_exit_point_effect_runs_again_before_termination() {
    let mut machine = initialized_probe();

    assert!(!poll_then_drop(machine.handle(Input::Leave, &mut ()), 1));
    assert!(!machine.is_terminated());

    assert_eq!(block_on(machine.handle(Input::Stay, &mut ())), None);

    assert_eq!(
        machine.termination(),
        Some(&Termination::Exited(Done::Finished))
    );
    assert_eq!(
        trace::take(),
        ["exit left", "exit group", "effect leave", "effect leave"]
    );
}

#[test]
fn dropped_terminate_effect_runs_again_before_termination() {
    let mut machine = initialized_probe();

    assert!(!poll_then_drop(machine.handle(Input::Stop, &mut ()), 1));
    assert!(!machine.is_terminated());

    assert_eq!(block_on(machine.handle(Input::Stay, &mut ())), None);

    assert!(machine.is_terminated());
    assert_eq!(trace::take(), ["effect stop", "effect stop"]);
}

#[test]
fn resume_completes_interrupted_exit_point_termination() {
    let mut machine = initialized_probe();

    assert!(!poll_then_drop(machine.handle(Input::Leave, &mut ()), 1));
    assert!(machine.is_pending());
    assert!(!machine.is_terminated());
    assert_eq!(machine.state(), &ProbeState::Left);

    assert_eq!(
        block_on(machine.resume(&mut ())),
        Some(&Termination::Exited(Done::Finished))
    );

    assert!(!machine.is_pending());
    assert_eq!(
        machine.termination(),
        Some(&Termination::Exited(Done::Finished))
    );
    assert_eq!(
        trace::take(),
        ["exit left", "exit group", "effect leave", "effect leave"]
    );
}

#[test]
fn resume_completes_interrupted_terminate() {
    let mut machine = initialized_probe();

    assert!(!poll_then_drop(machine.handle(Input::Stop, &mut ()), 1));
    assert!(machine.is_pending());

    assert_eq!(
        block_on(machine.resume(&mut ())),
        Some(&Termination::Terminated)
    );

    assert!(!machine.is_pending());
    assert!(machine.is_terminated());
    assert_eq!(trace::take(), ["effect stop", "effect stop"]);
}
